use crate::models::{
    BatchSecuritySummary, LoadProfile, LoadTestSummary, SecurityAuditReport,
};
use chrono::{DateTime, Local};
use std::fs;
use std::path::PathBuf;

fn format_timestamp_br(iso: &str) -> String {
    if let Ok(dt) = DateTime::parse_from_rfc3339(iso) {
        return dt.with_timezone(&Local).format("%d/%m/%Y %H:%M:%S").to_string();
    }
    iso.to_string()
}

fn truncate_chars(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        text.to_string()
    } else {
        let mut s: String = text.chars().take(max.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}

const PAGE_W: f64 = 595.0;
const PAGE_H: f64 = 842.0;
const MARGIN_X: f64 = 40.0;
const CONTENT_W: f64 = PAGE_W - 2.0 * MARGIN_X;
const TOP_Y: f64 = PAGE_H - 44.0;
const BOTTOM_Y: f64 = 52.0;

#[derive(Clone, Copy)]
enum Font {
    Regular, // F1 = Helvetica
    Bold,    // F2 = Helvetica-Bold
    Mono,    // F3 = Courier
}

impl Font {
    fn pdf_name(self) -> &'static str {
        match self {
            Font::Regular => "/F1",
            Font::Bold => "/F2",
            Font::Mono => "/F3",
        }
    }
}

/// Codifica texto UTF-8 para bytes WinAnsiEncoding (CP1252) escapados como string literal PDF.
fn encode_pdf_winansi(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() + 8);
    out.push(b'(');
    for ch in text.chars() {
        let code: u8 = match ch {
            '\u{0020}'..='\u{007E}' => ch as u8,
            '\u{00A0}'..='\u{00FF}' => ch as u8,
            '—' => 0x97,
            '–' => 0x96,
            '•' => 0x95,
            '…' => 0x85,
            '‘' => 0x91,
            '’' => 0x92,
            '“' => 0x93,
            '”' => 0x94,
            '€' => 0x80,
            '≤' => b'<',
            '≥' => b'>',
            '→' => b'>',
            '≈' => b'~',
            '\n' | '\r' | '\t' => b' ',
            _ => b'?',
        };
        match code {
            b'(' | b')' | b'\\' => {
                out.push(b'\\');
                out.push(code);
            }
            0x20..=0x7E => out.push(code),
            other => {
                let oct = format!("\\{:03o}", other);
                out.extend_from_slice(oct.as_bytes());
            }
        }
    }
    out.push(b')');
    out
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let limit = max_chars.max(12);
    let mut lines = Vec::new();

    for paragraph in text.split('\n') {
        let trimmed = paragraph.trim();
        if trimmed.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut current = String::new();
        for word in trimmed.split_whitespace() {
            if current.is_empty() {
                if word.chars().count() <= limit {
                    current.push_str(word);
                } else {
                    // Quebra palavra muito longa (como URLs ou hashes)
                    let mut buf = String::new();
                    for ch in word.chars() {
                        buf.push(ch);
                        if buf.chars().count() >= limit {
                            lines.push(std::mem::take(&mut buf));
                        }
                    }
                    current = buf;
                }
            } else if current.chars().count() + 1 + word.chars().count() <= limit {
                current.push(' ');
                current.push_str(word);
            } else {
                lines.push(std::mem::take(&mut current));
                if word.chars().count() <= limit {
                    current.push_str(word);
                } else {
                    let mut buf = String::new();
                    for ch in word.chars() {
                        buf.push(ch);
                        if buf.chars().count() >= limit {
                            lines.push(std::mem::take(&mut buf));
                        }
                    }
                    current = buf;
                }
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }

    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

struct PdfBuilder {
    pages: Vec<Vec<u8>>,
    cur: Vec<u8>,
    y: f64,
    doc_title: String,
}

impl PdfBuilder {
    fn new(doc_title: &str) -> Self {
        Self {
            pages: Vec::new(),
            cur: Vec::new(),
            y: TOP_Y,
            doc_title: doc_title.to_string(),
        }
    }

    fn push_cmd(&mut self, s: &str) {
        self.cur.extend_from_slice(s.as_bytes());
        self.cur.push(b'\n');
    }

    fn ensure_space(&mut self, needed_h: f64) {
        if self.y - needed_h < BOTTOM_Y {
            self.new_page();
        }
    }

    fn new_page(&mut self) {
        let finished = std::mem::take(&mut self.cur);
        self.pages.push(finished);
        self.y = TOP_Y;
        // Cabeçalho discreto em páginas de continuação
        self.draw_text(
            MARGIN_X,
            PAGE_H - 26.0,
            Font::Bold,
            8.5,
            (0.45, 0.45, 0.48),
            &format!("PULSE — {}", self.doc_title),
        );
        self.draw_line(MARGIN_X, PAGE_H - 33.0, PAGE_W - MARGIN_X, PAGE_H - 33.0, 0.5, (0.85, 0.85, 0.87));
        self.y = PAGE_H - 50.0;
    }

    fn draw_rect(&mut self, x: f64, y_bottom: f64, w: f64, h: f64, fill: (f64, f64, f64)) {
        self.push_cmd(&format!(
            "q {:.3} {:.3} {:.3} rg {:.2} {:.2} {:.2} {:.2} re f Q",
            fill.0, fill.1, fill.2, x, y_bottom, w, h
        ));
    }

    fn draw_bordered_rect(
        &mut self,
        x: f64,
        y_bottom: f64,
        w: f64,
        h: f64,
        fill: (f64, f64, f64),
        stroke: (f64, f64, f64),
        line_w: f64,
    ) {
        self.push_cmd(&format!(
            "q {:.3} {:.3} {:.3} rg {:.3} {:.3} {:.3} RG {:.2} w {:.2} {:.2} {:.2} {:.2} re B Q",
            fill.0, fill.1, fill.2, stroke.0, stroke.1, stroke.2, line_w, x, y_bottom, w, h
        ));
    }

    fn draw_line(
        &mut self,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        width: f64,
        color: (f64, f64, f64),
    ) {
        self.push_cmd(&format!(
            "q {:.3} {:.3} {:.3} RG {:.2} w {:.2} {:.2} m {:.2} {:.2} l S Q",
            color.0, color.1, color.2, width, x1, y1, x2, y2
        ));
    }

    fn draw_polyline(&mut self, pts: &[(f64, f64)], width: f64, color: (f64, f64, f64)) {
        if pts.len() < 2 {
            return;
        }
        let mut s = format!(
            "q {:.3} {:.3} {:.3} RG {:.2} w 1 J 1 j {:.2} {:.2} m ",
            color.0, color.1, color.2, width, pts[0].0, pts[0].1
        );
        for &(x, y) in &pts[1..] {
            s.push_str(&format!("{:.2} {:.2} l ", x, y));
        }
        s.push_str("S Q");
        self.push_cmd(&s);
    }

    fn draw_text(
        &mut self,
        x: f64,
        y: f64,
        font: Font,
        size: f64,
        color: (f64, f64, f64),
        text: &str,
    ) {
        let encoded = encode_pdf_winansi(text);
        self.cur.extend_from_slice(
            format!(
                "q {:.3} {:.3} {:.3} rg BT {} {:.1} Tf {:.2} {:.2} Td ",
                color.0, color.1, color.2, font.pdf_name(), size, x, y
            )
            .as_bytes(),
        );
        self.cur.extend_from_slice(&encoded);
        self.cur.extend_from_slice(b" Tj ET Q\n");
    }

    fn section_heading(&mut self, title: &str) {
        self.ensure_space(34.0);
        self.y -= 8.0;
        self.draw_rect(MARGIN_X, self.y - 12.0, 4.0, 14.0, (0.83, 0.35, 0.21));
        self.draw_text(MARGIN_X + 11.0, self.y - 10.0, Font::Bold, 12.5, (0.12, 0.13, 0.16), title);
        self.y -= 18.0;
        self.draw_line(MARGIN_X, self.y, PAGE_W - MARGIN_X, self.y, 0.6, (0.88, 0.86, 0.83));
        self.y -= 12.0;
    }

    fn draw_wrapped(
        &mut self,
        x: f64,
        font: Font,
        size: f64,
        line_h: f64,
        color: (f64, f64, f64),
        text: &str,
        max_chars: usize,
    ) {
        for line in wrap_text(text, max_chars) {
            self.ensure_space(line_h + 4.0);
            self.draw_text(x, self.y - size, font, size, color, &line);
            self.y -= line_h;
        }
    }

    fn build(mut self) -> Vec<u8> {
        let last = std::mem::take(&mut self.cur);
        self.pages.push(last);
        let total_pages = self.pages.len();

        // Adiciona rodapé com numeração em todas as páginas
        for (idx, page_buf) in self.pages.iter_mut().enumerate() {
            let footer = format!(
                "Pulse — Relatorio Tecnico Detalhado  |  Pagina {} de {}",
                idx + 1,
                total_pages
            );
            let encoded = encode_pdf_winansi(&footer);
            page_buf.extend_from_slice(
                format!(
                    "q 0.85 0.85 0.87 RG 0.5 w {:.2} 36 m {:.2} 36 l S Q\n",
                    MARGIN_X,
                    PAGE_W - MARGIN_X
                )
                .as_bytes(),
            );
            page_buf.extend_from_slice(
                format!("q 0.45 0.46 0.50 rg BT /F1 8.5 Tf {:.2} 22 Td ", MARGIN_X).as_bytes(),
            );
            page_buf.extend_from_slice(&encoded);
            page_buf.extend_from_slice(b" Tj ET Q\n");
        }

        // Estrutura de objetos PDF:
        // 1: Catalog
        // 2: Pages
        // 3: Font F1 Helvetica (WinAnsiEncoding)
        // 4: Font F2 Helvetica-Bold (WinAnsiEncoding)
        // 5: Font F3 Courier (WinAnsiEncoding)
        // 6..: para cada página: [Page obj, Content stream obj]
        let mut objects: Vec<Vec<u8>> = Vec::new();
        objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());

        let page_obj_ids: Vec<usize> = (0..total_pages).map(|i| 6 + i * 2).collect();
        let kids_str = page_obj_ids
            .iter()
            .map(|id| format!("{} 0 R", id))
            .collect::<Vec<_>>()
            .join(" ");
        objects.push(
            format!("<< /Type /Pages /Kids [ {} ] /Count {} >>", kids_str, total_pages).into_bytes(),
        );

        objects.push(
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
                .to_vec(),
        );
        objects.push(
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
                .to_vec(),
        );
        objects.push(
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>"
                .to_vec(),
        );

        for (i, stream) in self.pages.into_iter().enumerate() {
            let content_id = 6 + i * 2 + 1;
            let page_dict = format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.0} {:.0}] /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R >> >> /Contents {} 0 R >>",
                PAGE_W, PAGE_H, content_id
            );
            objects.push(page_dict.into_bytes());

            let mut content_obj = format!("<< /Length {} >>\nstream\n", stream.len()).into_bytes();
            content_obj.extend_from_slice(&stream);
            content_obj.extend_from_slice(b"\nendstream");
            objects.push(content_obj);
        }

        let mut pdf = Vec::new();
        pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

        let mut offsets = Vec::with_capacity(objects.len() + 1);
        offsets.push(0usize);

        for (idx, obj_bytes) in objects.iter().enumerate() {
            offsets.push(pdf.len());
            pdf.extend_from_slice(format!("{} 0 obj\n", idx + 1).as_bytes());
            pdf.extend_from_slice(obj_bytes);
            pdf.extend_from_slice(b"\nendobj\n");
        }

        let xref_pos = pdf.len();
        pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
        pdf.extend_from_slice(b"0000000000 65535 f \n");
        for off in offsets.iter().skip(1) {
            pdf.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
        }

        pdf.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
                objects.len() + 1,
                xref_pos
            )
            .as_bytes(),
        );

        pdf
    }
}

fn format_bytes_human(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

fn profile_label(p: &LoadProfile) -> &'static str {
    match p {
        LoadProfile::Constant => "Carga Constante",
        LoadProfile::RampUp => "Estresse Progressivo (Ramp-up)",
        LoadProfile::Spike => "Pico Súbito (Spike)",
    }
}

fn severity_style(sev: &str) -> (&'static str, (f64, f64, f64), (f64, f64, f64)) {
    match sev {
        "critical" => ("CRÍTICO", (0.72, 0.11, 0.11), (0.99, 0.93, 0.93)),
        "high" => ("ALTO", (0.80, 0.24, 0.22), (0.99, 0.94, 0.94)),
        "medium" => ("MÉDIO", (0.74, 0.45, 0.08), (0.99, 0.97, 0.92)),
        "low" => ("BAIXO", (0.20, 0.42, 0.62), (0.94, 0.96, 0.99)),
        _ => ("APROVADO", (0.16, 0.50, 0.34), (0.93, 0.98, 0.95)),
    }
}

pub fn generate_stress_pdf_bytes(s: &LoadTestSummary) -> Vec<u8> {
    let mut pdf = PdfBuilder::new("Relatório de Teste de Estresse");

    // Banner principal (coluna esquerda reservada sem sobrepor selo à direita)
    let banner_h = 92.0;
    let banner_bottom = pdf.y - banner_h;
    pdf.draw_rect(MARGIN_X, banner_bottom, CONTENT_W, banner_h, (0.12, 0.13, 0.17));
    pdf.draw_rect(MARGIN_X, banner_bottom, 6.0, banner_h, (0.83, 0.35, 0.21));
    pdf.draw_text(
        MARGIN_X + 18.0,
        pdf.y - 18.0,
        Font::Bold,
        8.2,
        (0.88, 0.56, 0.44),
        "PULSE  |  TESTE DE ESTRESSE E CARGA",
    );
    pdf.draw_text(
        MARGIN_X + 18.0,
        pdf.y - 36.0,
        Font::Bold,
        14.0,
        (0.98, 0.97, 0.95),
        "Relatório Detalhado de Desempenho",
    );
    pdf.draw_text(
        MARGIN_X + 18.0,
        pdf.y - 52.0,
        Font::Regular,
        9.2,
        (0.84, 0.86, 0.90),
        &truncate_chars(&format!("Cenário: {}  |  {}", s.name, profile_label(&s.profile)), 64),
    );
    pdf.draw_text(
        MARGIN_X + 18.0,
        pdf.y - 67.0,
        Font::Mono,
        8.4,
        (0.55, 0.78, 0.98),
        &truncate_chars(&format!("Alvo: {} {}", s.method, s.resolved_url), 66),
    );
    pdf.draw_text(
        MARGIN_X + 18.0,
        pdf.y - 82.0,
        Font::Regular,
        8.2,
        (0.70, 0.72, 0.78),
        &format!(
            "Data: {}  |  VUs: {}  |  Duração: {:.1}s  |  Tráfego: {}",
            format_timestamp_br(&s.timestamp),
            s.vus,
            s.duration_secs,
            format_bytes_human(s.bytes_received)
        ),
    );

    // Selo de Veredito SLA centralizado verticalmente à direita
    let (verdict_txt, verdict_col) = if s.aborted {
        ("INTERROMPIDO", (0.85, 0.56, 0.16))
    } else if s.thresholds_passed {
        ("SLA APROVADO", (0.18, 0.62, 0.40))
    } else {
        ("SLA REPROVADO", (0.80, 0.24, 0.22))
    };
    let badge_w = 104.0;
    let badge_h = 34.0;
    let badge_x = PAGE_W - MARGIN_X - badge_w - 14.0;
    let badge_y = banner_bottom + (banner_h - badge_h) / 2.0 + 4.0;
    pdf.draw_rect(badge_x, badge_y, badge_w, badge_h, verdict_col);
    pdf.draw_text(
        badge_x + 12.0,
        badge_y + 13.0,
        Font::Bold,
        9.0,
        (1.0, 1.0, 1.0),
        verdict_txt,
    );

    pdf.y = banner_bottom - 16.0;

    // 4 Cards KPI
    let kpi_w = (CONTENT_W - 24.0) / 4.0;
    let kpi_h = 56.0;
    let kpi_bottom = pdf.y - kpi_h;
    let ok_pct = if s.total_requests > 0 {
        (s.success_requests as f64 / s.total_requests as f64) * 100.0
    } else {
        0.0
    };
    let kpis = [
        ("VAZÃO (RPS)", format!("{:.1} req/s", s.rps), format!("{} VUs configurados", s.vus)),
        (
            "REQUISIÇÕES",
            format!("{}", s.total_requests),
            format!("{:.1}% sucesso ({} falhas)", ok_pct, s.failed_requests),
        ),
        (
            "LATÊNCIA P95",
            format!("{:.1} ms", s.p95_ms),
            format!("Média: {:.1} ms", s.avg_ms),
        ),
        (
            "TAXA DE ERRO",
            format!("{:.2}%", s.error_rate_pct),
            format!("p99: {:.1} ms", s.p99_ms),
        ),
    ];

    for (i, (lbl, val, sub)) in kpis.iter().enumerate() {
        let x = MARGIN_X + (i as f64) * (kpi_w + 8.0);
        pdf.draw_bordered_rect(
            x,
            kpi_bottom,
            kpi_w,
            kpi_h,
            (0.98, 0.97, 0.96),
            (0.88, 0.85, 0.81),
            0.7,
        );
        pdf.draw_text(x + 9.0, kpi_bottom + 41.0, Font::Bold, 7.5, (0.45, 0.43, 0.40), lbl);
        pdf.draw_text(x + 9.0, kpi_bottom + 21.0, Font::Bold, 14.0, (0.12, 0.13, 0.16), val);
        pdf.draw_text(x + 9.0, kpi_bottom + 7.5, Font::Regular, 7.8, (0.42, 0.41, 0.39), sub);
    }
    pdf.y = kpi_bottom - 14.0;

    // Seção: Latências detalhadas
    pdf.section_heading("Métricas Detalhadas de Latência");
    let lat_cols = [
        ("Mínima", format!("{:.1} ms", s.min_ms)),
        ("Média", format!("{:.1} ms", s.avg_ms)),
        ("Mediana (p50)", format!("{:.1} ms", s.p50_ms)),
        ("Percentil p95", format!("{:.1} ms", s.p95_ms)),
        ("Percentil p99", format!("{:.1} ms", s.p99_ms)),
        ("Máxima", format!("{:.1} ms", s.max_ms)),
    ];
    let col_w = CONTENT_W / 6.0;
    pdf.ensure_space(42.0);
    let row_y = pdf.y - 34.0;
    pdf.draw_bordered_rect(
        MARGIN_X,
        row_y,
        CONTENT_W,
        34.0,
        (0.97, 0.97, 0.98),
        (0.86, 0.86, 0.88),
        0.6,
    );
    for (i, (label, val)) in lat_cols.iter().enumerate() {
        let x = MARGIN_X + (i as f64) * col_w;
        if i > 0 {
            pdf.draw_line(x, row_y, x, row_y + 34.0, 0.5, (0.86, 0.86, 0.88));
        }
        pdf.draw_text(x + 7.0, row_y + 21.0, Font::Regular, 7.8, (0.45, 0.45, 0.48), label);
        pdf.draw_text(x + 7.0, row_y + 8.0, Font::Bold, 10.5, (0.12, 0.13, 0.16), val);
    }
    pdf.y = row_y - 12.0;

    // Critérios SLA & Observações
    if !s.threshold_notes.is_empty() {
        pdf.section_heading("Critérios de Aprovação (SLA) e Diagnóstico");
        for note in &s.threshold_notes {
            pdf.draw_wrapped(
                MARGIN_X + 6.0,
                Font::Regular,
                9.5,
                13.5,
                (0.18, 0.18, 0.20),
                &format!("• {}", note),
                96,
            );
        }
        pdf.y -= 6.0;
    }

    // Distribuição de Códigos HTTP
    pdf.section_heading("Distribuição de Códigos de Resposta HTTP");
    let mut status_vec: Vec<(&String, &u64)> = s.status_counts.iter().collect();
    status_vec.sort_by(|a, b| a.0.cmp(b.0));
    let total_req_f = s.total_requests.max(1) as f64;

    for (code, count) in status_vec {
        pdf.ensure_space(18.0);
        let pct = (*count as f64 / total_req_f) * 100.0;
        let bar_col = if code.starts_with('2') {
            (0.18, 0.58, 0.38)
        } else if code.starts_with('3') {
            (0.20, 0.45, 0.72)
        } else if code.starts_with('4') {
            (0.80, 0.52, 0.12)
        } else {
            (0.80, 0.24, 0.22)
        };
        let label = if code == "ERR" {
            "Erro de Rede".to_string()
        } else {
            format!("HTTP {}", code)
        };
        pdf.draw_text(MARGIN_X, pdf.y - 10.0, Font::Bold, 9.0, (0.15, 0.15, 0.18), &label);
        let bar_x = MARGIN_X + 90.0;
        let bar_max_w = 290.0;
        pdf.draw_rect(bar_x, pdf.y - 11.0, bar_max_w, 9.0, (0.93, 0.93, 0.94));
        pdf.draw_rect(
            bar_x,
            pdf.y - 11.0,
            (bar_max_w * (pct / 100.0)).max(2.0),
            9.0,
            bar_col,
        );
        pdf.draw_text(
            bar_x + bar_max_w + 10.0,
            pdf.y - 10.0,
            Font::Mono,
            8.5,
            (0.22, 0.22, 0.25),
            &format!("{} ({:.1}%)", count, pct),
        );
        pdf.y -= 17.0;
    }

    if !s.error_samples.is_empty() {
        pdf.y -= 4.0;
        pdf.draw_wrapped(
            MARGIN_X,
            Font::Bold,
            9.0,
            13.0,
            (0.75, 0.22, 0.20),
            &format!("Amostras de erro capturadas: {}", s.error_samples.join(" | ")),
            95,
        );
    }

    // Gráfico Vetorial da Linha do Tempo (RPS e p95)
    if s.timeline.len() >= 2 {
        pdf.section_heading("Gráfico de Evolução no Tempo (RPS e Latência p95)");
        pdf.ensure_space(135.0);
        let chart_h = 108.0;
        let chart_bottom = pdf.y - chart_h;
        let plot_x = MARGIN_X + 38.0;
        let plot_w = CONTENT_W - 84.0;
        pdf.draw_bordered_rect(
            plot_x,
            chart_bottom,
            plot_w,
            chart_h,
            (0.99, 0.99, 0.99),
            (0.86, 0.86, 0.88),
            0.6,
        );

        let max_t = s.timeline.last().map(|p| p.elapsed_secs).unwrap_or(1.0).max(0.5);
        let max_rps = s
            .timeline
            .iter()
            .map(|p| p.rps)
            .fold(5.0_f64, f64::max);
        let max_p95 = s
            .timeline
            .iter()
            .map(|p| p.p95_ms)
            .fold(50.0_f64, f64::max);

        // Linhas de grade
        for step in 0..=4 {
            let frac = step as f64 / 4.0;
            let gy = chart_bottom + frac * chart_h;
            pdf.draw_line(plot_x, gy, plot_x + plot_w, gy, 0.4, (0.91, 0.91, 0.93));
            pdf.draw_text(
                MARGIN_X,
                gy - 3.0,
                Font::Mono,
                7.2,
                (0.83, 0.35, 0.21),
                &format!("{:.0}", max_rps * frac),
            );
            pdf.draw_text(
                plot_x + plot_w + 4.0,
                gy - 3.0,
                Font::Mono,
                7.2,
                (0.75, 0.48, 0.10),
                &format!("{:.0}ms", max_p95 * frac),
            );
        }

        let rps_pts: Vec<(f64, f64)> = s
            .timeline
            .iter()
            .map(|p| {
                let x = plot_x + (p.elapsed_secs / max_t) * plot_w;
                let y = chart_bottom + (p.rps / max_rps) * chart_h;
                (x, y)
            })
            .collect();
        let p95_pts: Vec<(f64, f64)> = s
            .timeline
            .iter()
            .map(|p| {
                let x = plot_x + (p.elapsed_secs / max_t) * plot_w;
                let y = chart_bottom + (p.p95_ms / max_p95) * chart_h;
                (x, y)
            })
            .collect();

        pdf.draw_polyline(&rps_pts, 1.8, (0.83, 0.35, 0.21));
        pdf.draw_polyline(&p95_pts, 1.5, (0.82, 0.54, 0.12));

        pdf.draw_text(
            plot_x,
            chart_bottom - 13.0,
            Font::Bold,
            7.8,
            (0.83, 0.35, 0.21),
            "— RPS (req/s)",
        );
        pdf.draw_text(
            plot_x + 85.0,
            chart_bottom - 13.0,
            Font::Bold,
            7.8,
            (0.78, 0.50, 0.10),
            "— Latência p95 (ms)",
        );
        pdf.draw_text(
            plot_x + plot_w - 42.0,
            chart_bottom - 13.0,
            Font::Mono,
            7.5,
            (0.45, 0.45, 0.48),
            &format!("0s – {:.1}s", max_t),
        );
        pdf.y = chart_bottom - 24.0;
    }

    // Tabela detalhada segundo a segundo
    if !s.timeline.is_empty() {
        pdf.section_heading("Detalhamento da Linha do Tempo (Amostras de Execução)");
        let draw_table_head = |p: &mut PdfBuilder| {
            p.ensure_space(20.0);
            p.draw_rect(MARGIN_X, p.y - 16.0, CONTENT_W, 16.0, (0.93, 0.92, 0.90));
            p.draw_text(MARGIN_X + 6.0, p.y - 11.5, Font::Bold, 8.2, (0.20, 0.20, 0.23), "Tempo (s)");
            p.draw_text(MARGIN_X + 86.0, p.y - 11.5, Font::Bold, 8.2, (0.20, 0.20, 0.23), "VUs Ativos");
            p.draw_text(MARGIN_X + 170.0, p.y - 11.5, Font::Bold, 8.2, (0.20, 0.20, 0.23), "RPS");
            p.draw_text(MARGIN_X + 255.0, p.y - 11.5, Font::Bold, 8.2, (0.20, 0.20, 0.23), "Média (ms)");
            p.draw_text(MARGIN_X + 355.0, p.y - 11.5, Font::Bold, 8.2, (0.20, 0.20, 0.23), "p95 (ms)");
            p.draw_text(MARGIN_X + 445.0, p.y - 11.5, Font::Bold, 8.2, (0.20, 0.20, 0.23), "Erros");
            p.y -= 18.0;
        };

        draw_table_head(&mut pdf);
        for (i, pt) in s.timeline.iter().enumerate() {
            if pdf.y - 16.0 < BOTTOM_Y {
                pdf.new_page();
                draw_table_head(&mut pdf);
            }
            if i % 2 == 1 {
                pdf.draw_rect(MARGIN_X, pdf.y - 14.0, CONTENT_W, 14.0, (0.98, 0.98, 0.99));
            }
            pdf.draw_text(MARGIN_X + 6.0, pdf.y - 10.5, Font::Mono, 8.2, (0.22, 0.22, 0.25), &format!("{:.1}s", pt.elapsed_secs));
            pdf.draw_text(MARGIN_X + 86.0, pdf.y - 10.5, Font::Mono, 8.2, (0.22, 0.22, 0.25), &format!("{}", pt.active_vus));
            pdf.draw_text(MARGIN_X + 170.0, pdf.y - 10.5, Font::Mono, 8.2, (0.22, 0.22, 0.25), &format!("{:.1}", pt.rps));
            pdf.draw_text(MARGIN_X + 255.0, pdf.y - 10.5, Font::Mono, 8.2, (0.22, 0.22, 0.25), &format!("{:.1}", pt.avg_ms));
            pdf.draw_text(MARGIN_X + 355.0, pdf.y - 10.5, Font::Mono, 8.2, (0.22, 0.22, 0.25), &format!("{:.1}", pt.p95_ms));
            let err_col = if pt.errors > 0 { (0.78, 0.20, 0.18) } else { (0.22, 0.22, 0.25) };
            pdf.draw_text(MARGIN_X + 445.0, pdf.y - 10.5, Font::Mono, 8.2, err_col, &format!("{}", pt.errors));
            pdf.y -= 14.5;
        }
    }

    pdf.build()
}

fn append_security_report_body(pdf: &mut PdfBuilder, r: &SecurityAuditReport, show_route_header: bool) {
    if show_route_header {
        pdf.section_heading(&format!(
            "Endpoint: {} {}  (Nota: {}/100 — {})",
            r.method, r.target_url, r.score, r.grade_label
        ));
    }

    let issues: Vec<_> = r.findings.iter().filter(|f| f.severity != "ok").collect();
    let passed: Vec<_> = r.findings.iter().filter(|f| f.severity == "ok").collect();

    if !issues.is_empty() {
        if !show_route_header {
            pdf.section_heading(&format!(
                "Pontos de Atenção e Vulnerabilidades Encontradas ({})",
                issues.len()
            ));
        }

        for (idx, f) in issues.iter().enumerate() {
            let (sev_label, sev_fg, sev_bg) = severity_style(&f.severity);
            let title_lines = wrap_text(&format!("{}. [{}] {}", idx + 1, sev_label, f.title), 74);
            let cause_lines = wrap_text(&format!("O que causou: {}", f.description), 88);
            let route_lines = wrap_text(&format!("Rota testada: {} {}", r.method, r.target_url), 86);
            let ev_lines = wrap_text(&format!("Evidência: {}", f.evidence), 84);
            let rem_lines = wrap_text(&format!("Sugestão de correção: {}", f.remediation), 88);

            let card_h = 22.0
                + (title_lines.len() as f64) * 13.0
                + (route_lines.len() as f64) * 11.5
                + (cause_lines.len() as f64) * 12.0
                + (ev_lines.len() as f64) * 11.5
                + (rem_lines.len() as f64) * 12.0
                + 18.0;

            pdf.ensure_space(card_h + 10.0);
            let bottom = pdf.y - card_h;
            pdf.draw_bordered_rect(
                MARGIN_X,
                bottom,
                CONTENT_W,
                card_h,
                sev_bg,
                (0.84, 0.82, 0.80),
                0.6,
            );
            pdf.draw_rect(MARGIN_X, bottom, 4.5, card_h, sev_fg);

            let mut cy = pdf.y - 14.0;
            for tl in &title_lines {
                pdf.draw_text(MARGIN_X + 12.0, cy, Font::Bold, 10.0, sev_fg, tl);
                cy -= 13.0;
            }
            pdf.draw_text(
                MARGIN_X + 12.0,
                cy,
                Font::Bold,
                8.0,
                (0.42, 0.43, 0.47),
                &format!("Categoria: {}  |  Referência: {}", f.category, f.owasp_ref),
            );
            cy -= 13.0;

            for rl in &route_lines {
                pdf.draw_text(MARGIN_X + 12.0, cy, Font::Mono, 8.2, (0.15, 0.35, 0.58), rl);
                cy -= 11.5;
            }
            for cl in &cause_lines {
                pdf.draw_text(MARGIN_X + 12.0, cy, Font::Regular, 8.8, (0.15, 0.15, 0.18), cl);
                cy -= 12.0;
            }
            for el in &ev_lines {
                pdf.draw_text(MARGIN_X + 12.0, cy, Font::Mono, 8.0, (0.30, 0.30, 0.34), el);
                cy -= 11.5;
            }
            cy -= 2.0;
            for ml in &rem_lines {
                pdf.draw_text(MARGIN_X + 12.0, cy, Font::Bold, 8.6, (0.12, 0.36, 0.24), ml);
                cy -= 12.0;
            }

            pdf.y = bottom - 9.0;
        }
    }

    if !passed.is_empty() {
        if !show_route_header {
            pdf.section_heading(&format!("Verificações Aprovadas ({})", passed.len()));
        } else {
            pdf.ensure_space(20.0);
            pdf.draw_text(
                MARGIN_X,
                pdf.y - 10.0,
                Font::Bold,
                9.2,
                (0.16, 0.50, 0.34),
                &format!("Verificações Aprovadas ({}):", passed.len()),
            );
            pdf.y -= 16.0;
        }
        for f in passed {
            pdf.draw_wrapped(
                MARGIN_X + 4.0,
                Font::Regular,
                8.6,
                12.0,
                (0.16, 0.44, 0.28),
                &format!("[OK] {} ({}) — {}", f.title, f.owasp_ref, f.evidence),
                96,
            );
        }
        pdf.y -= 6.0;
    }
}

pub fn generate_security_pdf_bytes(
    single: Option<&SecurityAuditReport>,
    batch: Option<&BatchSecuritySummary>,
) -> Result<Vec<u8>, String> {
    let mut pdf = PdfBuilder::new("Relatório de Auditoria de Segurança (OWASP API)");

    if let Some(b) = batch {
        // Banner consolidado em lote (alinhado sem sobreposição)
        let banner_h = 92.0;
        let banner_bottom = pdf.y - banner_h;
        pdf.draw_rect(MARGIN_X, banner_bottom, CONTENT_W, banner_h, (0.12, 0.13, 0.17));
        pdf.draw_rect(MARGIN_X, banner_bottom, 6.0, banner_h, (0.24, 0.54, 0.86));
        pdf.draw_text(
            MARGIN_X + 18.0,
            pdf.y - 18.0,
            Font::Bold,
            8.2,
            (0.55, 0.78, 0.98),
            "PULSE  |  AUDITORIA DE SEGURANÇA (OWASP API)",
        );
        pdf.draw_text(
            MARGIN_X + 18.0,
            pdf.y - 37.0,
            Font::Bold,
            14.0,
            (0.98, 0.97, 0.95),
            "Relatório Consolidado de Segurança (Lote)",
        );
        pdf.draw_text(
            MARGIN_X + 18.0,
            pdf.y - 57.0,
            Font::Mono,
            8.6,
            (0.55, 0.78, 0.98),
            &truncate_chars(&format!("Base URL: {} ({})", b.base_url, b.source_label), 64),
        );
        pdf.draw_text(
            MARGIN_X + 18.0,
            pdf.y - 76.0,
            Font::Regular,
            8.4,
            (0.76, 0.78, 0.84),
            &format!(
                "Data: {}  |  Endpoints: {}  |  Tempo total: {} ms",
                format_timestamp_br(&b.timestamp),
                b.total_endpoints,
                b.duration_ms
            ),
        );
        let score_col = if b.average_score >= 85 {
            (0.18, 0.62, 0.40)
        } else if b.average_score >= 60 {
            (0.80, 0.52, 0.12)
        } else {
            (0.80, 0.24, 0.22)
        };
        let badge_w = 98.0;
        let badge_h = 48.0;
        let badge_x = PAGE_W - MARGIN_X - badge_w - 14.0;
        let badge_y = banner_bottom + (banner_h - badge_h) / 2.0;
        pdf.draw_rect(badge_x, badge_y, badge_w, badge_h, score_col);
        pdf.draw_text(
            badge_x + 16.0,
            badge_y + 26.0,
            Font::Bold,
            15.0,
            (1.0, 1.0, 1.0),
            &format!("{}/100", b.average_score),
        );
        pdf.draw_text(
            badge_x + 16.0,
            badge_y + 10.0,
            Font::Bold,
            8.8,
            (1.0, 1.0, 1.0),
            &b.grade_label,
        );
        pdf.y = banner_bottom - 16.0;

        // 5 Cards de Severidade
        draw_severity_cards(
            &mut pdf,
            b.critical_total,
            b.high_total,
            b.medium_total,
            b.low_total,
            b.passed_total,
        );

        // Tabela resumo dos endpoints
        pdf.section_heading("Resumo Geral por Endpoint");
        for rep in &b.reports {
            pdf.ensure_space(16.0);
            let line = format!(
                "{:<7} {:<48}  Nota: {:>3}/100  (Crit:{} Alto:{} Med:{})",
                rep.method,
                rep.target_url.chars().take(48).collect::<String>(),
                rep.score,
                rep.critical_count,
                rep.high_count,
                rep.medium_count
            );
            pdf.draw_text(MARGIN_X + 4.0, pdf.y - 10.0, Font::Mono, 8.0, (0.18, 0.18, 0.22), &line);
            pdf.y -= 14.0;
        }
        pdf.y -= 8.0;

        for rep in &b.reports {
            append_security_report_body(&mut pdf, rep, true);
        }

        return Ok(pdf.build());
    }

    if let Some(r) = single {
        let banner_h = 92.0;
        let banner_bottom = pdf.y - banner_h;
        pdf.draw_rect(MARGIN_X, banner_bottom, CONTENT_W, banner_h, (0.12, 0.13, 0.17));
        pdf.draw_rect(MARGIN_X, banner_bottom, 6.0, banner_h, (0.24, 0.54, 0.86));
        pdf.draw_text(
            MARGIN_X + 18.0,
            pdf.y - 18.0,
            Font::Bold,
            8.2,
            (0.55, 0.78, 0.98),
            "PULSE  |  AUDITORIA DE SEGURANÇA (OWASP API)",
        );
        pdf.draw_text(
            MARGIN_X + 18.0,
            pdf.y - 37.0,
            Font::Bold,
            14.0,
            (0.98, 0.97, 0.95),
            "Relatório de Auditoria de Segurança",
        );
        let route_line = truncate_chars(&format!("Rota testada: {} {}", r.method, r.target_url), 64);
        pdf.draw_text(
            MARGIN_X + 18.0,
            pdf.y - 57.0,
            Font::Mono,
            8.6,
            (0.55, 0.78, 0.98),
            &route_line,
        );
        pdf.draw_text(
            MARGIN_X + 18.0,
            pdf.y - 76.0,
            Font::Regular,
            8.4,
            (0.76, 0.78, 0.84),
            &format!(
                "Data: {}  |  Verificações: {}  |  Duração: {} ms",
                format_timestamp_br(&r.timestamp),
                r.total_checks,
                r.duration_ms
            ),
        );

        let score_col = if r.score >= 85 {
            (0.18, 0.62, 0.40)
        } else if r.score >= 60 {
            (0.80, 0.52, 0.12)
        } else {
            (0.80, 0.24, 0.22)
        };
        let badge_w = 98.0;
        let badge_h = 48.0;
        let badge_x = PAGE_W - MARGIN_X - badge_w - 14.0;
        let badge_y = banner_bottom + (banner_h - badge_h) / 2.0;
        pdf.draw_rect(badge_x, badge_y, badge_w, badge_h, score_col);
        pdf.draw_text(
            badge_x + 16.0,
            badge_y + 26.0,
            Font::Bold,
            15.0,
            (1.0, 1.0, 1.0),
            &format!("{}/100", r.score),
        );
        pdf.draw_text(
            badge_x + 16.0,
            badge_y + 10.0,
            Font::Bold,
            8.8,
            (1.0, 1.0, 1.0),
            &r.grade_label,
        );
        pdf.y = banner_bottom - 16.0;

        draw_severity_cards(
            &mut pdf,
            r.critical_count,
            r.high_count,
            r.medium_count,
            r.low_count,
            r.passed_checks,
        );
        append_security_report_body(&mut pdf, r, false);
        return Ok(pdf.build());
    }

    Err("Nenhum relatório de segurança disponível para exportar.".to_string())
}

fn draw_severity_cards(
    pdf: &mut PdfBuilder,
    critical: usize,
    high: usize,
    medium: usize,
    low: usize,
    passed: usize,
) {
    let items = [
        ("CRÍTICO", critical, (0.72, 0.11, 0.11)),
        ("ALTO", high, (0.80, 0.24, 0.22)),
        ("MÉDIO", medium, (0.74, 0.45, 0.08)),
        ("BAIXO", low, (0.20, 0.42, 0.62)),
        ("APROVADOS", passed, (0.16, 0.50, 0.34)),
    ];
    let w = (CONTENT_W - 24.0) / 5.0;
    let h = 48.0;
    let bottom = pdf.y - h;
    for (i, (label, count, col)) in items.iter().enumerate() {
        let x = MARGIN_X + (i as f64) * (w + 6.0);
        pdf.draw_bordered_rect(x, bottom, w, h, (0.98, 0.98, 0.99), (0.86, 0.86, 0.88), 0.7);
        pdf.draw_rect(x, bottom + h - 3.5, w, 3.5, *col);
        pdf.draw_text(x + 8.0, bottom + 31.0, Font::Bold, 7.5, (0.42, 0.43, 0.47), label);
        pdf.draw_text(x + 8.0, bottom + 11.0, Font::Bold, 15.0, *col, &format!("{}", count));
    }
    pdf.y = bottom - 14.0;
}

pub fn write_export_bytes(export_dir: &str, filename: &str, bytes: &[u8]) -> Result<String, String> {
    let dir_trimmed = export_dir.trim();
    if dir_trimmed.is_empty() {
        return Err("Configure uma pasta padrão de exportações em Configurações.".to_string());
    }
    let dir_path = PathBuf::from(dir_trimmed);
    fs::create_dir_all(&dir_path)
        .map_err(|e| format!("Não foi possível criar a pasta '{}': {}", dir_trimmed, e))?;

    let safe_name: String = filename
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            other => other,
        })
        .collect();
    let full_path = dir_path.join(safe_name);
    fs::write(&full_path, bytes)
        .map_err(|e| format!("Falha ao salvar arquivo em '{}': {}", full_path.display(), e))?;
    Ok(full_path.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{SecurityFinding, TimelinePoint};
    use std::collections::HashMap;

    #[test]
    fn test_generate_stress_pdf_valid_structure() {
        let mut status_counts = HashMap::new();
        status_counts.insert("200".to_string(), 180);
        status_counts.insert("500".to_string(), 5);
        let summary = LoadTestSummary {
            id: "run-1".into(),
            name: "Teste de Produção — Pagamentos".into(),
            timestamp: "2026-12-25T17:30:00Z".into(),
            method: "POST".into(),
            resolved_url: "https://api.exemplo.com/pagamentos".into(),
            profile: LoadProfile::RampUp,
            vus: 50,
            duration_secs: 10.0,
            total_requests: 185,
            success_requests: 180,
            failed_requests: 5,
            error_rate_pct: 2.7,
            rps: 18.5,
            avg_ms: 120.4,
            p50_ms: 95.0,
            p95_ms: 340.0,
            p99_ms: 510.0,
            min_ms: 22.0,
            max_ms: 680.0,
            bytes_received: 245_000,
            status_counts,
            error_samples: vec!["HTTP 500".into()],
            timeline: vec![
                TimelinePoint { elapsed_secs: 1.0, rps: 12.0, avg_ms: 90.0, p95_ms: 210.0, errors: 0, active_vus: 20 },
                TimelinePoint { elapsed_secs: 2.0, rps: 24.0, avg_ms: 135.0, p95_ms: 340.0, errors: 2, active_vus: 50 },
            ],
            thresholds_passed: false,
            threshold_notes: vec!["Taxa de erro acima do limite (2.70% > 2.0%)".into()],
            aborted: false,
        };

        let bytes = generate_stress_pdf_bytes(&summary);
        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        assert!(bytes.ends_with(b"%%EOF\n"));
        assert!(bytes.len() > 1500);
    }

    #[test]
    fn test_generate_security_pdf_valid_structure() {
        let report = SecurityAuditReport {
            id: "sec-1".into(),
            name: "GET /protected".into(),
            method: "GET".into(),
            target_url: "http://127.0.0.1:3000/protected".into(),
            score: 72,
            grade_label: "Bom".into(),
            total_checks: 2,
            passed_checks: 1,
            critical_count: 0,
            high_count: 1,
            medium_count: 0,
            low_count: 0,
            duration_ms: 240,
            timestamp: "2026-12-25T17:30:00Z".into(),
            findings: vec![
                SecurityFinding {
                    id: "f1".into(),
                    category: "Política CORS".into(),
                    owasp_ref: "API8 — Má Configuração".into(),
                    severity: "high".into(),
                    title: "CORS permissivo".into(),
                    description: "Atenção: origem externa liberada sem restrição.".into(),
                    evidence: "Access-Control-Allow-Origin: *".into(),
                    remediation: "Restrinja para os domínios oficiais da aplicação.".into(),
                },
                SecurityFinding {
                    id: "f2".into(),
                    category: "Autenticação".into(),
                    owasp_ref: "API2".into(),
                    severity: "ok".into(),
                    title: "Token inválido rejeitado".into(),
                    description: "Bloqueado com 401.".into(),
                    evidence: "HTTP 401".into(),
                    remediation: "Nenhuma ação.".into(),
                },
            ],
        };

        let bytes = generate_security_pdf_bytes(Some(&report), None).expect("pdf válido");
        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        assert!(bytes.ends_with(b"%%EOF\n"));
        assert!(bytes.len() > 1200);
    }
}
