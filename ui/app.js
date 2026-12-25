(() => {
  const isTauri = Boolean(window.__TAURI__ && window.__TAURI__.core);
  const invoke = isTauri ? window.__TAURI__.core.invoke : null;
  const listen = isTauri && window.__TAURI__.event ? window.__TAURI__.event.listen : null;

  const PAGE_META = {
    api: {
      title: "Testar API",
      subtitle: "Envie requisições REST ou GraphQL, valide contratos e inspecione respostas em tempo real."
    },
    websocket: {
      title: "Cliente WebSocket",
      subtitle: "Conecte-se a servidores ws:// ou wss:// e troque mensagens em tempo real."
    },
    stress: {
      title: "Teste de Estresse & Carga",
      subtitle: "Avalie estabilidade, latência p95/p99 e capacidade de resposta sob múltiplos usuários."
    },
    health: {
      title: "Saúde de Aplicações",
      subtitle: "Monitore disponibilidade, tempo de resposta e integridade dos seus serviços."
    },
    security: {
      title: "Auditoria de Segurança de APIs",
      subtitle: "Identifique riscos de cabeçalhos, CORS, autenticação, vazamentos e rate limiting (OWASP API)."
    },
    environments: {
      title: "Ambientes e Variáveis",
      subtitle: "Alterne facilmente entre Desenvolvimento, Localhost e Produção protegendo segredos."
    },
    history: {
      title: "Histórico de Execuções",
      subtitle: "Revise os testes recentes de API, carga e monitoramento em um só lugar."
    },
    settings: {
      title: "Configurações e Conforto Visual",
      subtitle: "Personalize temas acessíveis, tamanho de fonte, exportações e backups do workspace."
    },
    about: {
      title: "Sobre o Pulse",
      subtitle: "Conheça a arquitetura, os módulos, a privacidade dos seus dados e os atalhos da aplicação."
    }
  };

  const BUTTON_TOOLTIPS = {
    // Sidebar & Coleções
    "btn-open-import": "Abre o importador para trazer requisições de comandos cURL, Postman Collection v2 ou OpenAPI/Swagger.",
    "btn-clear-collections": "Remove todas as coleções e requisições salvas da barra lateral (pede confirmação).",
    "btn-new-request": "Abre o modal para criar uma nova coleção de requisições.",

    // Testar API
    "btn-api-discover": "Busca automaticamente os endpoints disponíveis na {{base_url}} via OpenAPI/Swagger ou índice JSON.",
    "btn-open-datadriven": "Executa a requisição atual várias vezes usando uma tabela CSV ou JSON como massa de dados.",
    "btn-copy-curl": "Copia a requisição atual como comando cURL pronto para o terminal, mascarando segredos.",
    "btn-send-to-stress": "Envia este endpoint diretamente para a aba Teste de Estresse já preenchido.",
    "btn-save-request": "Salva as alterações da requisição atual dentro da coleção selecionada.",
    "btn-delete-request": "Exclui permanentemente a requisição atualmente aberta da coleção.",
    "btn-send-request": "Dispara a requisição HTTP/GraphQL agora usando o motor nativo em Rust (atalho Ctrl+Enter).",
    "btn-api-discover-run": "Executa a busca de endpoints na URL informada ao lado.",
    "btn-api-discover-close": "Fecha o painel de descoberta de endpoints.",
    "btn-add-param": "Adiciona um novo parâmetro de consulta (?chave=valor) à URL da requisição.",
    "btn-add-header": "Adiciona um novo cabeçalho HTTP personalizado à requisição.",
    "btn-gql-introspect": "Consulta o __schema GraphQL da URL para inspecionar queries e mutations disponíveis.",
    "btn-format-json": "Indenta e formata automaticamente o JSON digitado no corpo da requisição.",
    "btn-add-assertion": "Adiciona uma nova regra automática de validação (status, latência, JSON ou cabeçalho).",
    "btn-copy-response": "Copia todo o corpo retornado pela API para a área de transferência.",
    "btn-extract-var": "Extrai o valor do campo JSON informado e salva em uma variável do ambiente ativo.",

    // WebSocket
    "btn-ws-connect": "Abre uma conexão WebSocket em tempo real com o endereço ws:// ou wss:// informado.",
    "btn-ws-disconnect": "Encerra a conexão WebSocket ativa com segurança.",
    "btn-ws-format": "Formata o conteúdo da mensagem como JSON indentado.",
    "btn-ws-send": "Envia a mensagem digitada através da conexão WebSocket aberta (atalho Ctrl+Enter).",
    "btn-ws-clear": "Limpa todas as mensagens registradas no painel de log do WebSocket.",

    // Teste de Estresse
    "btn-stress-discover": "Abre o buscador automático de endpoints da {{base_url}} para escolher o alvo do estresse.",
    "btn-stress-discover-run": "Busca os endpoints disponíveis na URL informada.",
    "btn-stress-discover-close": "Fecha o painel de endpoints descobertos.",
    "btn-start-stress": "Inicia a simulação de usuários virtuais concorrentes contra o endpoint configurado.",
    "btn-stop-stress": "Interrompe imediatamente todos os usuários virtuais e consolida os dados coletados até o momento.",
    "btn-export-stress-pdf": "Gera um relatório técnico completo em PDF (com gráfico vetorial e tabela) na pasta padrão de exportações.",
    "btn-export-stress-json": "Exporta todas as métricas e a linha do tempo do teste de estresse em formato JSON.",
    "btn-export-stress-html": "Salva um relatório visual em HTML pronto para abrir em qualquer navegador.",

    // Saúde de Apps
    "btn-add-health": "Abre o formulário para cadastrar uma nova aplicação ou endpoint no monitoramento.",
    "btn-run-health": "Verifica simultaneamente disponibilidade, HTTPS, status e latência de todas as aplicações cadastradas.",
    "btn-cancel-health": "Fecha o formulário de cadastro sem salvar.",
    "btn-save-health": "Salva o novo endpoint na lista de monitoramento de saúde.",

    // Segurança
    "btn-sec-discover": "Busca os endpoints disponíveis na {{base_url}} para escolher rapidamente qual auditar.",
    "btn-sec-discover-run": "Executa a busca de rotas na URL informada.",
    "btn-sec-discover-close": "Fecha o painel de endpoints descobertos.",
    "btn-sec-add-target": "Adiciona o método e a URL digitados acima à lista de auditoria múltipla.",
    "btn-sec-load-base": "Descobre todos os endpoints da {{base_url}} e adiciona todos marcados à fila de auditoria.",
    "btn-sec-load-collections": "Carrega todas as requisições salvas das suas coleções na fila de auditoria.",
    "btn-sec-check-all": "Marca todos os endpoints da lista para serem auditados juntos.",
    "btn-sec-uncheck-all": "Desmarca todos os endpoints da lista.",
    "btn-sec-clear-targets": "Remove todos os endpoints da lista de auditoria múltipla.",
    "btn-run-security": "Executa a auditoria defensiva (OWASP API) no endpoint alvo ou nos endpoints marcados em paralelo.",
    "btn-run-batch-security": "Descobre automaticamente todas as rotas da {{base_url}} e audita todas em paralelo num único relatório.",
    "btn-export-sec-pdf": "Gera o relatório completo de segurança em PDF (individual ou consolidado em lote) na pasta de exportações.",
    "btn-export-sec-md": "Exporta o relatório em Markdown (.md) com erro, causa, rota testada e sugestão de correção.",
    "btn-export-sec-json": "Exporta os dados estruturados da auditoria de segurança em JSON.",
    "btn-export-sec-html": "Salva o relatório de segurança em HTML pronto para compartilhar ou visualizar no navegador.",

    // Ambientes & Certificados
    "btn-add-env": "Cria um novo ambiente (ex.: Homologação ou Produção) com variáveis e certificados independentes.",
    "btn-add-env-var": "Adiciona uma nova variável {{chave}} ao ambiente selecionado.",
    "btn-delete-env": "Exclui permanentemente o ambiente selecionado e suas variáveis.",
    "btn-tls-pfx-upload": "Seleciona um arquivo de certificado digital A1 (.pfx ou .p12) do seu computador.",
    "btn-tls-pfx-clear": "Remove o certificado .pfx/.p12 e a senha salvos neste ambiente.",
    "btn-tls-cert-upload": "Carrega um arquivo de certificado público (.crt, .cer ou .pem) para autenticação mTLS.",
    "btn-tls-cert-toggle": "Abre ou fecha o campo de texto para colar ou inspecionar o certificado PEM manualmente.",
    "btn-tls-cert-clear": "Remove o certificado público carregado deste ambiente.",
    "btn-tls-key-upload": "Carrega o arquivo de chave privada (.key ou .pem) em formato PEM sem senha.",
    "btn-tls-key-toggle": "Abre ou fecha o campo para colar a chave privada PEM manualmente.",
    "btn-tls-key-clear": "Remove a chave privada salva deste ambiente.",
    "btn-tls-ca-upload": "Carrega um certificado de Autoridade Certificadora (CA raiz) customizado para servidores internos.",
    "btn-tls-ca-toggle": "Abre ou fecha o campo para colar o certificado CA PEM manualmente.",
    "btn-tls-ca-clear": "Remove o certificado CA customizado deste ambiente.",

    // Histórico
    "btn-compare-stress": "Compara lado a lado os dois testes de estresse selecionados (Baseline vs Atual).",
    "btn-export-history": "Salva todo o histórico de execuções em formato JSON na pasta padrão de exportações.",
    "btn-clear-history": "Apaga todos os registros exibidos no histórico de execuções.",
    "btn-close-compare": "Fecha o painel de comparação entre testes de estresse.",

    // Configurações
    "btn-pick-export-dir": "Abre o seletor de pastas do Windows para escolher onde salvar suas exportações.",
    "btn-open-export-dir": "Abre a pasta padrão de exportações diretamente no Explorador de Arquivos.",
    "btn-reset-export-dir": "Restaura a pasta padrão original (Downloads\\Pulse Reports).",
    "btn-import-workspace": "Restaura coleções, ambientes e monitores a partir de um arquivo de backup (.json) do Pulse.",
    "btn-export-workspace": "Exporta coleções, ambientes e monitores em um arquivo JSON para backup ou compartilhamento.",

    // Modais
    "btn-close-col-modal": "Fecha a janela sem criar uma nova coleção.",
    "btn-cancel-col-modal": "Cancela a criação da coleção e volta à tela anterior.",
    "btn-close-import-modal": "Fecha a janela de importação.",
    "btn-cancel-import-modal": "Cancela a importação sem alterar suas coleções.",
    "btn-import-file": "Seleciona um arquivo .json do Postman ou OpenAPI/Swagger no computador.",
    "btn-confirm-import": "Processa o cURL ou JSON informado e adiciona as requisições às suas coleções.",
    "btn-close-dd-modal": "Fecha a janela de teste orientado a dados.",
    "btn-cancel-dd-modal": "Fecha a janela sem executar novas iterações.",
    "btn-dd-load-file": "Carrega um arquivo .csv ou .json do computador como massa de dados.",
    "btn-run-datadriven": "Executa a requisição atual uma vez para cada linha da massa de dados informada.",
    "btn-close-runner-modal": "Fecha o relatório do executor de coleção.",
    "btn-done-runner-modal": "Conclui e fecha o relatório do executor de coleção.",
    "btn-close-confirm-modal": "Fecha o diálogo de confirmação sem excluir nada.",
    "btn-cancel-confirm-modal": "Cancela a ação e mantém os dados intactos.",
    "btn-accept-confirm-modal": "Confirma e executa permanentemente a exclusão solicitada."
  };

  function resolveButtonTooltip(el) {
    if (!el) return "";
    if (el.dataset.help) return el.dataset.help;
    if (el.dataset.tip) return el.dataset.tip;
    if (el.id && BUTTON_TOOLTIPS[el.id]) return BUTTON_TOOLTIPS[el.id];

    // Navegação principal
    if (el.matches(".nav-item")) {
      const map = {
        api: "Testar endpoints REST e GraphQL, configurar headers/auth e validar respostas.",
        websocket: "Conectar em servidores WebSocket (ws:// e wss://) e trocar mensagens ao vivo.",
        stress: "Simular múltiplos usuários virtuais e medir RPS, latência p95/p99 e SLA.",
        health: "Monitorar disponibilidade, HTTPS, status e tempo de resposta de aplicações.",
        security: "Executar auditoria defensiva OWASP API em um ou múltiplos endpoints.",
        environments: "Gerenciar variáveis {{chave}}, segredos e certificados digitais (TLS/mTLS).",
        history: "Consultar, reabrir e comparar execuções anteriores de API, carga e segurança.",
        settings: "Escolher temas acessíveis, ajustar fonte, pasta de exportação e backups.",
        about: "Ver informações sobre o Pulse, privacidade, atalhos e comandos CLI."
      };
      return map[el.dataset.view] || "";
    }

    // Abas internas
    if (el.matches(".tab")) {
      const map = {
        params: "Configura parâmetros de consulta (?chave=valor) enviados na URL.",
        headers: "Configura cabeçalhos HTTP personalizados enviados na requisição.",
        auth: "Define a autenticação da requisição (Bearer, Basic Auth ou API Key).",
        body: "Edita o corpo da requisição em JSON, GraphQL, texto ou formulário.",
        assertions: "Define regras automáticas para validar status, tempo de resposta e campos JSON.",
        "resp-body": "Mostra o corpo completo da resposta formatado com destaque de sintaxe.",
        "resp-assertions": "Exibe quais regras de validação passaram ou falharam nesta resposta.",
        "resp-headers": "Lista todos os cabeçalhos HTTP retornados pelo servidor."
      };
      return map[el.dataset.tab] || "";
    }

    // Perfis de carga
    if (el.matches(".profile-card")) {
      const map = {
        constant: "Mantém todos os usuários virtuais ativos do início ao fim do teste.",
        ramp_up: "Aumenta os usuários gradualmente durante o tempo de Ramp-up para achar o ponto de saturação.",
        spike: "Começa com carga leve e dispara repentinamente todos os usuários para testar picos de tráfego."
      };
      return map[el.dataset.profile] || "";
    }

    // Filtros de histórico e segurança
    if (el.matches(".filter-pill")) {
      const f = el.dataset.filter || el.dataset.secFilter;
      const map = {
        all: "Exibe todos os registros sem filtro.",
        api: "Mostra apenas testes de API e execuções de coleções.",
        load: "Mostra apenas testes de estresse e carga.",
        health: "Mostra apenas verificações de saúde de aplicações.",
        security: "Mostra apenas auditorias de segurança (OWASP API).",
        issues: "Mostra apenas achados que precisam de atenção ou correção.",
        high: "Filtra somente problemas de severidade Crítica ou Alta.",
        ok: "Mostra apenas verificações que foram aprovadas sem problemas."
      };
      return map[f] || "";
    }

    // Modo claro / escuro
    if (el.matches(".mode-switch-btn")) {
      return el.dataset.mode === "dark"
        ? "Ativa o Dark Mode dedicado com fundo escuro moderno."
        : "Ativa o Modo Claro acolhedor (Papel Quente) sem brilho excessivo.";
    }

    // Botões dinâmicos
    if (el.matches(".collection-group-run")) return `Executa em sequência todas as requisições da coleção "${el.dataset.runCol || ""}".`;
    if (el.matches(".collection-group-add")) return `Cria uma nova requisição diretamente dentro da coleção "${el.dataset.addInCol || ""}".`;
    if (el.matches(".collection-group-del")) return `Exclui a coleção "${el.dataset.delCol || ""}" e todas as suas requisições (pede confirmação).`;
    if (el.matches(".collection-item")) return "Abre esta requisição salva no editor de Testar API.";
    if (el.matches(".collection-item-del")) return "Exclui esta requisição da coleção salva.";
    if (el.matches(".row-del")) return "Remove esta linha da lista.";
    if (el.matches(".hist-reopen-btn")) return "Reabre o relatório completo desta execução na respectiva aba.";
    if (el.matches(".batch-ep-chip")) {
      return el.dataset.batchIdx === "-1"
        ? "Exibe a visão consolidada com os achados de todos os endpoints auditados."
        : "Filtra o relatório abaixo para inspecionar somente este endpoint.";
    }
    if (el.matches(".theme-card")) return "Aplica imediatamente este tema visual em toda a aplicação.";
    if (el.matches(".discovery-item")) return "Seleciona este endpoint e preenche automaticamente método, rota e corpo de exemplo.";
    if (el.matches("[data-del-health]")) return "Remove esta aplicação da lista de monitoramento de saúde.";
    if (el.matches(".env-item")) return "Seleciona este ambiente para editar suas variáveis e certificados digitais.";
    if (el.matches("button[type='submit']") && el.closest("#new-collection-form")) {
      return "Cria a nova coleção com o nome digitado e abre a primeira requisição.";
    }

    return el.getAttribute("title") || "";
  }

  const THEMES = [
    {
      id: "light",
      group: "general",
      name: "Papel Quente",
      tag: "Modo Claro · Diurno",
      isDark: false,
      desc: "Fundo creme suave sem branco ofuscante. Ideal para ambientes iluminados reduzindo reflexo e fotofobia.",
      preview: { bg: "#f7f4ef", card: "#ffffff", accent: "#d45a36", key: "#0451a5", str: "#22863a", ok: "#2a7f56" }
    },
    {
      id: "dark-mode",
      group: "general",
      name: "Dark Mode",
      tag: "Modo Escuro Padrão",
      isDark: true,
      desc: "Modo escuro moderno em grafite azulado equilibrado com destaque azul nítido. Ativado automaticamente ao escolher Modo Escuro.",
      preview: { bg: "#111318", card: "#1b1f28", accent: "#4f8ff7", key: "#79c0ff", str: "#7ee787", ok: "#3ecf8e" }
    },
    {
      id: "dark",
      group: "general",
      name: "Obsidiana Suave",
      tag: "Astigmatismo",
      isDark: true,
      desc: "Grafite quente com texto off-white (sem preto puro), reduzindo o efeito de halo/borramento em quem tem astigmatismo.",
      preview: { bg: "#161412", card: "#221f1c", accent: "#e9724e", key: "#79c0ff", str: "#98c379", ok: "#4dbb84" }
    },
    {
      id: "sepia",
      group: "general",
      name: "Sépia Leitura",
      tag: "Fadiga & Enxaqueca",
      isDark: false,
      desc: "Tons quentes de pergaminho inspirados em leitores digitais. Diminui a emissão de luz azul em longas jornadas.",
      preview: { bg: "#f3ead8", card: "#fbf6eb", accent: "#b8532a", key: "#275580", str: "#2a6d48", ok: "#2f6f4e" }
    },
    {
      id: "sage-dark",
      group: "general",
      name: "Floresta Calma",
      tag: "Descanso Noturno",
      isDark: true,
      desc: "Verde-musgo escuro de baixíssimo contraste agressivo. Acalma a vista e traz conforto em uso noturno prolongado.",
      preview: { bg: "#131b18", card: "#1e2a25", accent: "#5bbf8e", key: "#83c9e8", str: "#a7d99c", ok: "#6bd09d" }
    },
    {
      id: "nord",
      group: "general",
      name: "Noite Nórdica",
      tag: "Foco Suave",
      isDark: true,
      desc: "Cinza-azulado frio equilibrado sem brilhos estridentes. Excelente para leitura contínua de JSON e métricas.",
      preview: { bg: "#1d222c", card: "#28303e", accent: "#7aa2f7", key: "#88c0d0", str: "#a3be8c", ok: "#8fbcbb" }
    },
    {
      id: "dracula",
      group: "general",
      name: "Dracula",
      tag: "Clássico Dev",
      isDark: true,
      desc: "Baseado no icônico tema Dracula: fundo escuro roxo-grafite (#282a36) com destaques vibrantes em roxo, ciano, rosa e verde.",
      preview: { bg: "#21222c", card: "#282a36", accent: "#bd93f9", key: "#8be9fd", str: "#f1fa8c", ok: "#50fa7b" }
    },
    {
      id: "high-contrast",
      group: "general",
      name: "Alto Contraste AAA",
      tag: "Baixa Visão · WCAG AAA",
      isDark: true,
      desc: "Bordas reforçadas, texto branco nítido e destaques em amarelo e ciano de altíssima legibilidade (contraste ≥ 7:1).",
      preview: { bg: "#0b0d12", card: "#151a24", accent: "#ffd449", key: "#6ce5ff", str: "#7df5a8", ok: "#5cf2a7" }
    },
    {
      id: "cb-protanopia",
      group: "colorblind",
      name: "Protanopia",
      tag: "Sem Vermelho",
      isDark: false,
      desc: "Projetado para deficiência na percepção de vermelho: evita vermelhos escuros e usa Azul Royal, Ciano e Dourado de alta distinção.",
      preview: { bg: "#f4f6fa", card: "#ffffff", accent: "#005fcc", key: "#0050a8", str: "#007382", ok: "#9e7300" }
    },
    {
      id: "cb-deuteranopia",
      group: "colorblind",
      name: "Deuteranopia",
      tag: "Sem Verde · Okabe-Ito",
      isDark: false,
      desc: "Projetado para deficiência na percepção de verde: separa estados usando Azul forte, Laranja-vermelhão e Roxo (paleta Okabe-Ito).",
      preview: { bg: "#f5f7fa", card: "#ffffff", accent: "#0072b2", key: "#005b8f", str: "#007a6e", ok: "#c94c00" }
    },
    {
      id: "cb-tritanopia",
      group: "colorblind",
      name: "Tritanopia",
      tag: "Sem Azul / Amarelo",
      isDark: false,
      desc: "Projetado para deficiência azul/amarelo: usa Turquesa profundo, Vermelho Carmesim e Rosa-escuro com separação máxima.",
      preview: { bg: "#f8f5f6", card: "#ffffff", accent: "#007d79", key: "#006b68", str: "#b31942", ok: "#c62828" }
    },
    {
      id: "cb-achromatopsia",
      group: "colorblind",
      name: "Acromatopsia",
      tag: "Monocromático",
      isDark: false,
      desc: "Projetado para visão monocromática (sem cores): diferencia elementos por luminância, bordas (sólida/tracejada), negrito e itálico.",
      preview: { bg: "#f2f3f5", card: "#ffffff", accent: "#1c2026", key: "#0f1115", str: "#3e4450", ok: "#565d6b" }
    }
  ];

  let workspace = {
    active_environment_id: null,
    export_dir: "",
    environments: [],
    requests: [],
    health_targets: [],
    history: []
  };

  let currentRequest = null;
  let lastResponse = null;
  let selectedEnvId = null;
  let stressProfile = "constant";
  let stressTimeline = [];
  let lastStressSummary = null;
  let stressRunning = false;
  let stressDiscoveredBody = null;
  let discoveryCache = { api: [], stress: [], sec: [] };
  let lastSecurityReport = null;
  let lastBatchSecurity = null;
  let secBatchSelectedIdx = -1; // -1 = todos consolidados, >=0 = endpoint específico
  let secTargets = []; // [{ id, name, method, url, body_type, body, selected }]
  let secFilter = "all";
  let pendingConfirmAction = null;
  let selectedCompareIds = [];
  let activeWs = null;
  let wsMessages = [];

  function openConfirmModal({ title, message, confirmLabel = "Excluir", onConfirm }) {
    pendingConfirmAction = onConfirm;
    $("#confirm-modal-title").textContent = title;
    $("#confirm-modal-message").textContent = message;
    $("#btn-accept-confirm-modal").textContent = confirmLabel;
    $("#confirm-modal").classList.remove("hidden");
  }

  function closeConfirmModal() {
    $("#confirm-modal").classList.add("hidden");
    pendingConfirmAction = null;
  }
  let healthResultsMap = {};
  let historyFilter = "all";
  const variableRefreshers = new Set();
  let tooltipHideTimer = null;
  let activeTooltipKey = null;

  const $ = (sel) => document.querySelector(sel);
  const $$ = (sel) => Array.from(document.querySelectorAll(sel));

  function uid(prefix = "id") {
    return `${prefix}-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`;
  }

  function escapeHtml(str) {
    return String(str ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function showToast(msg, action = null) {
    const container = $("#toast-container");
    const el = document.createElement("div");
    el.className = "toast";
    const span = document.createElement("span");
    span.textContent = msg;
    el.appendChild(span);

    if (action && action.label && typeof action.onClick === "function") {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "toast-action";
      btn.textContent = action.label;
      btn.addEventListener("click", () => {
        action.onClick();
        el.remove();
      });
      el.appendChild(btn);
    }

    container.appendChild(el);
    setTimeout(() => {
      el.style.opacity = "0";
      el.style.transition = "opacity 0.2s ease";
      setTimeout(() => el.remove(), 220);
    }, action ? 5200 : 2900);
  }

  function formatBytes(bytes) {
    if (!bytes) return "0 B";
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
  }

  function formatTime(iso) {
    try {
      const d = new Date(iso);
      return d.toLocaleString("pt-BR", {
        day: "2-digit",
        month: "2-digit",
        hour: "2-digit",
        minute: "2-digit",
        second: "2-digit"
      });
    } catch {
      return iso;
    }
  }

  function getActiveEnvironment() {
    return workspace.environments.find((e) => e.id === workspace.active_environment_id) || null;
  }

  async function persistWorkspace() {
    if (invoke) {
      try {
        await invoke("save_workspace", { workspace });
      } catch (err) {
        console.error("Erro ao salvar workspace:", err);
      }
    } else {
      localStorage.setItem("pulso_workspace_fallback", JSON.stringify(workspace));
    }
  }

  async function loadWorkspace() {
    if (invoke) {
      workspace = await invoke("get_workspace");
    } else {
      const cached = localStorage.getItem("pulso_workspace_fallback");
      if (cached) {
        workspace = JSON.parse(cached);
      } else {
        workspace = {
          active_environment_id: "env-dev",
          environments: [
            {
              id: "env-dev",
              name: "Desenvolvimento",
              variables: [
                { key: "base_url", value: "https://jsonplaceholder.typicode.com", is_secret: false, enabled: true }
              ]
            }
          ],
          requests: [
            {
              id: "req-1",
              name: "Listar publicações",
              collection: "API de Exemplo",
              method: "GET",
              url: "{{base_url}}/posts",
              headers: [{ key: "Accept", value: "application/json", enabled: true }],
              params: [{ key: "_limit", value: "5", enabled: true }],
              auth: { type: "none" },
              body_type: "none",
              body: "",
              timeout_ms: 10000,
              assertions: [
                { id: "a1", target: "status", field: null, operator: "equals", expected: "200", enabled: true }
              ]
            }
          ],
          health_targets: [
            {
              id: "ht-1",
              name: "JSONPlaceholder API",
              url: "https://jsonplaceholder.typicode.com/todos/1",
              expected_status: 200,
              max_latency_ms: 1200,
              keyword: "userId"
            }
          ],
          history: []
        };
      }
    }

    currentRequest = workspace.requests.length
      ? structuredClone(workspace.requests[0])
      : createBlankRequest();
    selectedEnvId = workspace.active_environment_id || (workspace.environments[0]?.id ?? null);

    renderAll();
  }

  function createBlankRequest() {
    return {
      id: uid("req"),
      name: "Nova requisição",
      collection: "Geral",
      method: "GET",
      url: "{{base_url}}/",
      headers: [{ key: "Accept", value: "application/json", enabled: true }],
      params: [],
      auth: { type: "none" },
      body_type: "none",
      body: "",
      timeout_ms: 10000,
      assertions: [
        { id: uid("as"), target: "status", field: null, operator: "is_2xx", expected: "", enabled: true }
      ]
    };
  }

  function addHistoryEntry(entry) {
    workspace.history.unshift({
      id: uid("hist"),
      timestamp: new Date().toISOString(),
      ...entry
    });
    if (workspace.history.length > 80) {
      workspace.history = workspace.history.slice(0, 80);
    }
    $("#history-count-badge").textContent = workspace.history.length;
    renderHistory();
    persistWorkspace();
  }

  /* ==================== THEME, ACCESSIBILITY & NAVIGATION ==================== */
  function renderThemeCardsInto(containerEl, list, activeId) {
    if (!containerEl) return;
    containerEl.innerHTML = list
      .map((t) => {
        const p = t.preview;
        return `
      <button type="button" class="theme-card ${t.id === activeId ? "active" : ""}" data-select-theme="${t.id}">
        <div class="theme-preview" style="background:${p.bg};">
          <div class="theme-preview-top">
            <div class="theme-preview-dots">
              <span style="background:${p.accent};"></span>
              <span style="background:${p.ok};"></span>
              <span style="background:${p.key};"></span>
            </div>
            <span style="font-size:10px;font-weight:700;color:${p.accent};">${escapeHtml(t.tag)}</span>
          </div>
          <div class="theme-preview-code" style="background:${p.card};">
            <span style="color:${p.key};">"status"</span><span style="opacity:0.6;">: </span><span style="color:${p.str};">"ok"</span>
          </div>
        </div>
        <div class="theme-card-head">
          <span class="theme-card-title">${escapeHtml(t.name)}</span>
          ${t.id === activeId ? `<span class="badge ok">Ativo</span>` : ""}
        </div>
        <p class="theme-card-desc">${escapeHtml(t.desc)}</p>
      </button>`;
      })
      .join("");

    containerEl.querySelectorAll("[data-select-theme]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const chosen = btn.dataset.selectTheme;
        applyTheme(chosen);
        localStorage.setItem("pulso_theme", chosen);
        const meta = THEMES.find((x) => x.id === chosen);
        if (meta) showToast(`Tema "${meta.name}" aplicado.`);
      });
    });
  }

  function renderThemeGallery(activeId) {
    const activeTheme = THEMES.find((t) => t.id === activeId) || THEMES[0];
    const badge = $("#settings-active-theme-badge");
    if (badge) badge.textContent = activeTheme.name;

    $$("#appearance-mode-switch .mode-switch-btn").forEach((btn) => {
      const isDarkBtn = btn.dataset.mode === "dark";
      btn.classList.toggle("active", isDarkBtn === activeTheme.isDark);
    });

    renderThemeCardsInto(
      $("#theme-cards-grid"),
      THEMES.filter((t) => t.group === "general"),
      activeId
    );
    renderThemeCardsInto(
      $("#colorblind-cards-grid"),
      THEMES.filter((t) => t.group === "colorblind"),
      activeId
    );
  }

  function parseStoredFontSizePx() {
    const raw = localStorage.getItem("pulso_font_size");
    if (!raw || raw === "normal") return 14;
    if (raw === "comfortable") return 15.5;
    if (raw === "large") return 17;
    const num = Number(raw);
    return Number.isFinite(num) ? Math.min(26, Math.max(11, num)) : 14;
  }

  function applyVisualComfort() {
    const px = parseStoredFontSizePx();
    const readingSpace = localStorage.getItem("pulso_reading_space") === "true";
    const reduceMotion = localStorage.getItem("pulso_reduce_motion") === "true";

    document.documentElement.style.setProperty("--base-font-size", `${px}px`);
    document.documentElement.style.setProperty("--code-font-size", `${Math.max(10.5, px - 1)}px`);
    document.documentElement.setAttribute("data-reading-space", String(readingSpace));
    document.documentElement.setAttribute("data-reduce-motion", String(reduceMotion));

    $$('input[name="font_size_preset"]').forEach((r) => {
      r.checked = Math.abs(Number(r.value) - px) < 0.05;
    });
    const customInput = $("#setting-font-size-custom");
    if (customInput && document.activeElement !== customInput) {
      customInput.value = String(px);
    }
    const rs = $("#setting-reading-space");
    if (rs) rs.checked = readingSpace;
    const rm = $("#setting-reduce-motion");
    if (rm) rm.checked = reduceMotion;
  }

  function initTheme() {
    let saved = localStorage.getItem("pulso_theme") || "light";
    if (saved === "colorblind") saved = "cb-deuteranopia";
    applyTheme(saved);
    applyVisualComfort();

    $$("#appearance-mode-switch .mode-switch-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        const targetTheme = btn.dataset.mode === "dark" ? "dark-mode" : "light";
        applyTheme(targetTheme);
        localStorage.setItem("pulso_theme", targetTheme);
        showToast(btn.dataset.mode === "dark" ? "Modo Escuro (Dark Mode) ativado." : "Modo Claro (Papel Quente) ativado.");
      });
    });

    $$('input[name="font_size_preset"]').forEach((radio) => {
      radio.addEventListener("change", () => {
        localStorage.setItem("pulso_font_size", radio.value);
        applyVisualComfort();
      });
    });

    const customFontInput = $("#setting-font-size-custom");
    if (customFontInput) {
      const commitFontSize = () => {
        const val = Number(customFontInput.value);
        if (!Number.isFinite(val)) return;
        const clamped = Math.min(26, Math.max(11, val));
        localStorage.setItem("pulso_font_size", String(clamped));
        applyVisualComfort();
      };
      customFontInput.addEventListener("input", () => {
        const val = Number(customFontInput.value);
        if (Number.isFinite(val) && val >= 11 && val <= 26) {
          localStorage.setItem("pulso_font_size", String(val));
          applyVisualComfort();
        }
      });
      customFontInput.addEventListener("change", () => {
        commitFontSize();
        customFontInput.value = String(parseStoredFontSizePx());
      });
    }

    $("#setting-reading-space").addEventListener("change", (e) => {
      localStorage.setItem("pulso_reading_space", String(e.target.checked));
      applyVisualComfort();
    });

    $("#setting-reduce-motion").addEventListener("change", (e) => {
      localStorage.setItem("pulso_reduce_motion", String(e.target.checked));
      applyVisualComfort();
    });
  }

  function applyTheme(themeId) {
    const valid = THEMES.find((t) => t.id === themeId) || THEMES[0];
    document.documentElement.setAttribute("data-theme", valid.id);
    renderThemeGallery(valid.id);
  }

  function switchView(viewName) {
    $$(".nav-item").forEach((b) => b.classList.toggle("active", b.dataset.view === viewName));
    $$(".view").forEach((v) => v.classList.toggle("active", v.id === `view-${viewName}`));
    const meta = PAGE_META[viewName] || PAGE_META.api;
    $("#page-title").textContent = meta.title;
    $("#page-subtitle").textContent = meta.subtitle;
  }

  function initTabs() {
    $$(".tabs").forEach((tabBar) => {
      const group = tabBar.dataset.tabGroup;
      tabBar.addEventListener("click", (e) => {
        const btn = e.target.closest(".tab");
        if (!btn) return;
        const target = btn.dataset.tab;
        tabBar.querySelectorAll(".tab").forEach((t) => t.classList.toggle("active", t === btn));
        const panelsWrap = document.querySelector(`.tab-panels[data-tab-group="${group}"]`);
        if (panelsWrap) {
          panelsWrap.querySelectorAll(".tab-panel").forEach((p) => {
            p.classList.toggle("active", p.dataset.panel === target);
          });
        }
      });
    });
  }

  /* ==================== RENDER COLLECTIONS & ENV SELECTOR ==================== */
  function renderCollections() {
    const container = $("#collections-list");
    const clearBtn = $("#btn-clear-collections");
    if (clearBtn) {
      clearBtn.classList.toggle("hidden", workspace.requests.length === 0);
    }

    if (!workspace.requests.length) {
      container.innerHTML = `<div class="collections-empty">Nenhuma coleção salva.<br/>Clique em <strong>+</strong> para criar uma.</div>`;
    } else {
      const grouped = {};
      workspace.requests.forEach((req) => {
        const col = (req.collection || "Geral").trim() || "Geral";
        if (!grouped[col]) grouped[col] = [];
        grouped[col].push(req);
      });

      container.innerHTML = Object.entries(grouped)
        .map(([colName, items]) => {
          const rows = items
            .map(
              (r) => `
              <div class="collection-item-row ${currentRequest && r.id === currentRequest.id ? "active" : ""}">
                <button class="collection-item" data-req-id="${escapeHtml(r.id)}">
                  <span class="method-pill method-${escapeHtml(r.method)}">${escapeHtml(r.method)}</span>
                  <span class="collection-item-name">${escapeHtml(r.name)}</span>
                </button>
                <button type="button" class="collection-item-del" data-del-req="${escapeHtml(r.id)}" title="Excluir requisição">×</button>
              </div>`
            )
            .join("");
          return `<div>
            <div class="collection-group-header">
              <span class="collection-group-title">${escapeHtml(colName)}</span>
              <div class="collection-group-actions">
                <button type="button" class="collection-group-run" data-run-col="${escapeHtml(colName)}" title="Executar todas as requisições de ${escapeHtml(colName)}">▶</button>
                <button type="button" class="collection-group-add" data-add-in-col="${escapeHtml(colName)}" title="Nova requisição em ${escapeHtml(colName)}">+</button>
                <button type="button" class="collection-group-del" data-del-col="${escapeHtml(colName)}" title="Excluir coleção ${escapeHtml(colName)}">
                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14" stroke-linecap="round" stroke-linejoin="round"/></svg>
                </button>
              </div>
            </div>
            ${rows}
          </div>`;
        })
        .join("");

      container.querySelectorAll(".collection-group-run").forEach((btn) => {
        btn.addEventListener("click", (e) => {
          e.stopPropagation();
          runCollectionSuite(btn.dataset.runCol);
        });
      });

      container.querySelectorAll(".collection-group-add").forEach((btn) => {
        btn.addEventListener("click", (e) => {
          e.stopPropagation();
          const colName = btn.dataset.addInCol || "Geral";
          const fresh = createBlankRequest();
          fresh.collection = colName;
          currentRequest = fresh;
          workspace.requests.push(structuredClone(fresh));
          persistWorkspace();
          renderApiForm();
          renderCollections();
          switchView("api");
          $("#req-url").focus();
          showToast(`Nova requisição criada em "${colName}".`);
        });
      });

      container.querySelectorAll(".collection-group-del").forEach((btn) => {
        btn.addEventListener("click", (e) => {
          e.stopPropagation();
          const colName = btn.dataset.delCol;
          const count = workspace.requests.filter(
            (r) => ((r.collection || "Geral").trim() || "Geral") === colName
          ).length;
          openConfirmModal({
            title: `Excluir coleção "${colName}"?`,
            message: `Isso removerá permanentemente ${count} requisição(ões) salva(s) nesta coleção.`,
            confirmLabel: "Excluir coleção",
            onConfirm: () => {
              workspace.requests = workspace.requests.filter(
                (r) => ((r.collection || "Geral").trim() || "Geral") !== colName
              );
              if (
                currentRequest &&
                ((currentRequest.collection || "Geral").trim() || "Geral") === colName
              ) {
                currentRequest = workspace.requests.length
                  ? structuredClone(workspace.requests[0])
                  : createBlankRequest();
              }
              persistWorkspace();
              renderCollections();
              renderApiForm();
              showToast(`Coleção "${colName}" excluída.`);
            }
          });
        });
      });

      container.querySelectorAll(".collection-item").forEach((btn) => {
        btn.addEventListener("click", () => {
          const found = workspace.requests.find((r) => r.id === btn.dataset.reqId);
          if (found) {
            currentRequest = structuredClone(found);
            renderApiForm();
            renderCollections();
            switchView("api");
          }
        });
      });

      container.querySelectorAll(".collection-item-del").forEach((btn) => {
        btn.addEventListener("click", (e) => {
          e.stopPropagation();
          deleteRequestById(btn.dataset.delReq);
        });
      });
    }

    // Update stress and security source pickers
    const optionsHtml =
      `<option value="">— Escolher uma requisição salva —</option>` +
      workspace.requests
        .map((r) => `<option value="${escapeHtml(r.id)}">[${escapeHtml(r.method)}] ${escapeHtml(r.name)}</option>`)
        .join("");
    $("#stress-source-select").innerHTML = optionsHtml;
    const secSelect = $("#sec-source-select");
    if (secSelect) secSelect.innerHTML = optionsHtml;
  }

  function deleteRequestById(reqId) {
    if (!reqId) return;
    workspace.requests = workspace.requests.filter((r) => r.id !== reqId);
    if (currentRequest && currentRequest.id === reqId) {
      currentRequest = workspace.requests.length
        ? structuredClone(workspace.requests[0])
        : createBlankRequest();
    }
    persistWorkspace();
    renderCollections();
    renderApiForm();
    showToast("Requisição excluída.");
  }

  function ensureEnvTls(env) {
    if (!env) return null;
    if (!env.tls) {
      env.tls = {
        enabled: false,
        cert_filename: "",
        cert_pem: "",
        key_filename: "",
        key_pem: "",
        pfx_filename: "",
        pfx_base64: "",
        pfx_password: "",
        ca_filename: "",
        ca_pem: "",
        accept_invalid_certs: false
      };
    }
    return env.tls;
  }

  function renderTopEnvSelect() {
    const sel = $("#active-env-select");
    sel.innerHTML =
      `<option value="">Sem ambiente</option>` +
      workspace.environments
        .map(
          (e) =>
            `<option value="${escapeHtml(e.id)}" ${e.id === workspace.active_environment_id ? "selected" : ""}>${escapeHtml(e.name)}</option>`
        )
        .join("");

    const active = getActiveEnvironment();
    const hasActiveTls = Boolean(
      active &&
        active.tls &&
        active.tls.enabled &&
        (active.tls.pfx_base64?.trim() || active.tls.cert_pem?.trim() || active.tls.ca_pem?.trim() || active.tls.accept_invalid_certs)
    );
    const mtlsBadge = $("#top-mtls-badge");
    if (mtlsBadge) mtlsBadge.classList.toggle("hidden", !hasActiveTls);
  }

  /* ==================== API FORM RENDER & SYNC ==================== */
  function renderApiForm() {
    if (!currentRequest) return;
    $("#req-name").value = currentRequest.name || "";
    $("#req-collection").value = currentRequest.collection || "Geral";
    $("#req-method").value = currentRequest.method || "GET";
    $("#req-url").value = currentRequest.url || "";
    $("#req-timeout").value = currentRequest.timeout_ms || 10000;
    $("#req-body").value = currentRequest.body || "";

    const btype = currentRequest.body_type || "none";
    $$('input[name="body_type"]').forEach((r) => {
      r.checked = r.value === btype;
    });
    if (btype === "graphql") {
      try {
        const parsed = JSON.parse(currentRequest.body || "{}");
        $("#gql-query").value = parsed.query || "";
        $("#gql-variables").value = parsed.variables ? JSON.stringify(parsed.variables, null, 2) : "";
      } catch {
        $("#gql-query").value = currentRequest.body || "";
        $("#gql-variables").value = "";
      }
    }
    updateBodyEditorHighlight();

    renderKeyValueRows("#params-rows", currentRequest.params, () => {
      $("#count-params").textContent = currentRequest.params.filter((p) => p.enabled && p.key).length;
    });
    renderKeyValueRows("#headers-rows", currentRequest.headers, () => {
      $("#count-headers").textContent = currentRequest.headers.filter((h) => h.enabled && h.key).length;
    });
    renderAuthFields();
    renderAssertionsEditor();
    refreshAllVariableHighlights();

    $("#count-params").textContent = currentRequest.params.filter((p) => p.enabled && p.key).length;
    $("#count-headers").textContent = currentRequest.headers.filter((h) => h.enabled && h.key).length;
    $("#count-assertions").textContent = currentRequest.assertions.filter((a) => a.enabled).length;
  }

  function renderKeyValueRows(containerSel, list, onUpdate) {
    const wrap = $(containerSel);
    if (!list.length) {
      wrap.innerHTML = `<p class="muted-text" style="padding: 8px 2px;">Nenhum item configurado.</p>`;
      return;
    }
    wrap.innerHTML = list
      .map(
        (item, idx) => `
      <div class="kv-row" data-idx="${idx}">
        <input type="checkbox" class="kv-en" ${item.enabled ? "checked" : ""} />
        <input type="text" class="kv-key" placeholder="Chave" value="${escapeHtml(item.key)}" />
        <input type="text" class="kv-val" placeholder="Valor" value="${escapeHtml(item.value)}" />
        <button type="button" class="row-del" title="Remover">×</button>
      </div>`
      )
      .join("");

    wrap.querySelectorAll(".kv-row").forEach((row) => {
      const idx = Number(row.dataset.idx);
      row.querySelector(".kv-en").addEventListener("change", (e) => {
        list[idx].enabled = e.target.checked;
        onUpdate();
      });
      row.querySelector(".kv-key").addEventListener("input", (e) => {
        list[idx].key = e.target.value;
        onUpdate();
      });
      row.querySelector(".kv-val").addEventListener("input", (e) => {
        list[idx].value = e.target.value;
        onUpdate();
      });
      enhanceVariableInput(row.querySelector(".kv-val"));
      row.querySelector(".row-del").addEventListener("click", () => {
        list.splice(idx, 1);
        renderKeyValueRows(containerSel, list, onUpdate);
        onUpdate();
      });
    });
  }

  function renderAuthFields() {
    const auth = currentRequest.auth || { type: "none" };
    $("#auth-type").value = auth.type || "none";
    const wrap = $("#auth-fields");

    if (auth.type === "bearer") {
      wrap.innerHTML = `
        <div class="field">
          <label>Token Bearer</label>
          <input id="auth-bearer-token" type="text" placeholder="Cole seu token ou use {{api_token}}" value="${escapeHtml(auth.token || "")}" />
        </div>`;
      $("#auth-bearer-token").addEventListener("input", (e) => {
        currentRequest.auth = { type: "bearer", token: e.target.value };
      });
      enhanceVariableInput($("#auth-bearer-token"), { mono: true });
    } else if (auth.type === "basic") {
      wrap.innerHTML = `
        <div class="field-row two-col">
          <div class="field">
            <label>Usuário</label>
            <input id="auth-basic-user" type="text" value="${escapeHtml(auth.username || "")}" />
          </div>
          <div class="field">
            <label>Senha</label>
            <input id="auth-basic-pass" type="password" value="${escapeHtml(auth.password || "")}" />
          </div>
        </div>`;
      const sync = () => {
        currentRequest.auth = {
          type: "basic",
          username: $("#auth-basic-user").value,
          password: $("#auth-basic-pass").value
        };
      };
      $("#auth-basic-user").addEventListener("input", sync);
      $("#auth-basic-pass").addEventListener("input", sync);
    } else if (auth.type === "api_key") {
      wrap.innerHTML = `
        <div class="field-row three-col">
          <div class="field">
            <label>Nome da Chave</label>
            <input id="auth-apikey-key" type="text" placeholder="X-API-Key" value="${escapeHtml(auth.key || "")}" />
          </div>
          <div class="field">
            <label>Valor</label>
            <input id="auth-apikey-val" type="text" placeholder="{{api_token}}" value="${escapeHtml(auth.value || "")}" />
          </div>
          <div class="field">
            <label>Enviar em</label>
            <select id="auth-apikey-loc">
              <option value="header" ${auth.location !== "query" ? "selected" : ""}>Cabeçalho</option>
              <option value="query" ${auth.location === "query" ? "selected" : ""}>Query Param</option>
            </select>
          </div>
        </div>`;
      const sync = () => {
        currentRequest.auth = {
          type: "api_key",
          key: $("#auth-apikey-key").value,
          value: $("#auth-apikey-val").value,
          location: $("#auth-apikey-loc").value
        };
      };
      $("#auth-apikey-key").addEventListener("input", sync);
      $("#auth-apikey-val").addEventListener("input", sync);
      $("#auth-apikey-loc").addEventListener("change", sync);
      enhanceVariableInput($("#auth-apikey-val"), { mono: true });
    } else {
      wrap.innerHTML = `<p class="muted-text">Nenhuma credencial adicional será enviada automaticamente.</p>`;
    }
  }

  function renderAssertionsEditor() {
    const wrap = $("#assertions-rows");
    const list = currentRequest.assertions;
    if (!list.length) {
      wrap.innerHTML = `<p class="muted-text" style="padding: 8px 2px;">Adicione regras para validar automaticamente status, latência, cabeçalhos ou campos JSON.</p>`;
      return;
    }

    wrap.innerHTML = list
      .map(
        (rule, idx) => `
      <div class="assertion-edit-row" data-idx="${idx}">
        <input type="checkbox" class="as-en" ${rule.enabled ? "checked" : ""} />
        <select class="as-target">
          <option value="status" ${rule.target === "status" ? "selected" : ""}>Status HTTP</option>
          <option value="response_time_ms" ${rule.target === "response_time_ms" ? "selected" : ""}>Latência (ms)</option>
          <option value="json_path" ${rule.target === "json_path" ? "selected" : ""}>Campo JSON</option>
          <option value="body_contains" ${rule.target === "body_contains" ? "selected" : ""}>Corpo contém</option>
          <option value="header" ${rule.target === "header" ? "selected" : ""}>Cabeçalho</option>
        </select>
        <input type="text" class="as-field" placeholder="${rule.target === "json_path" ? "ex: data.id ou 0.title" : rule.target === "header" ? "ex: content-type" : "(não aplicável)"}" value="${escapeHtml(rule.field || "")}" ${rule.target !== "json_path" && rule.target !== "header" ? "disabled" : ""} />
        <select class="as-op">
          <option value="equals" ${rule.operator === "equals" ? "selected" : ""}>igual a</option>
          <option value="is_2xx" ${rule.operator === "is_2xx" ? "selected" : ""}>é 2xx</option>
          <option value="less_than" ${rule.operator === "less_than" ? "selected" : ""}>menor que</option>
          <option value="contains" ${rule.operator === "contains" ? "selected" : ""}>contém</option>
          <option value="exists" ${rule.operator === "exists" ? "selected" : ""}>existe</option>
          <option value="not_equals" ${rule.operator === "not_equals" ? "selected" : ""}>diferente de</option>
        </select>
        <input type="text" class="as-exp" placeholder="Esperado" value="${escapeHtml(rule.expected || "")}" ${rule.operator === "is_2xx" || rule.operator === "exists" ? "disabled" : ""} />
        <button type="button" class="row-del">×</button>
      </div>`
      )
      .join("");

    wrap.querySelectorAll(".assertion-edit-row").forEach((row) => {
      const idx = Number(row.dataset.idx);
      row.querySelector(".as-en").addEventListener("change", (e) => {
        list[idx].enabled = e.target.checked;
        $("#count-assertions").textContent = list.filter((a) => a.enabled).length;
      });
      row.querySelector(".as-target").addEventListener("change", (e) => {
        list[idx].target = e.target.value;
        if (e.target.value === "response_time_ms") list[idx].operator = "less_than";
        if (e.target.value === "body_contains") list[idx].operator = "contains";
        renderAssertionsEditor();
      });
      row.querySelector(".as-field").addEventListener("input", (e) => {
        list[idx].field = e.target.value || null;
      });
      row.querySelector(".as-op").addEventListener("change", (e) => {
        list[idx].operator = e.target.value;
        renderAssertionsEditor();
      });
      row.querySelector(".as-exp").addEventListener("input", (e) => {
        list[idx].expected = e.target.value;
      });
      row.querySelector(".row-del").addEventListener("click", () => {
        list.splice(idx, 1);
        renderAssertionsEditor();
        $("#count-assertions").textContent = list.filter((a) => a.enabled).length;
      });
    });
  }

  function lookupVariable(varName) {
    const env = getActiveEnvironment();
    if (!env) {
      return {
        status: "unresolved",
        name: varName,
        value: "",
        isSecret: false,
        envName: "Sem ambiente"
      };
    }
    const found = env.variables.find((v) => v.enabled && v.key.trim() === varName);
    if (!found || !String(found.value || "").length) {
      return {
        status: "unresolved",
        name: varName,
        value: "",
        isSecret: Boolean(found?.is_secret),
        envName: env.name
      };
    }
    return {
      status: found.is_secret ? "secret" : "resolved",
      name: varName,
      value: String(found.value),
      isSecret: Boolean(found.is_secret),
      envName: env.name
    };
  }

  function renderVariableTokensInEscaped(escapedText) {
    return escapedText.replace(/\{\{\s*([^{}\s]+)\s*\}\}/g, (match, varName) => {
      const info = lookupVariable(varName);
      return `<span class="var-token var-${info.status}" data-var="${escapeHtml(varName)}">${match}</span>`;
    });
  }

  function showVariableTooltip(varName, anchorRect) {
    const tooltip = $("#var-tooltip");
    if (!tooltip) return;
    if (tooltipHideTimer) {
      clearTimeout(tooltipHideTimer);
      tooltipHideTimer = null;
    }

    const info = lookupVariable(varName);
    const cacheKey = `${varName}|${info.status}|${info.value}|${info.envName}`;
    if (activeTooltipKey !== cacheKey || tooltip.classList.contains("hidden")) {
      activeTooltipKey = cacheKey;
      const nameClass =
        info.status === "secret" ? "secret" : info.status === "unresolved" ? "missing" : "";

      let bodyHtml = "";
      let copyBtnHtml = "";
      if (info.status === "resolved") {
        bodyHtml = `<div class="var-tooltip-val">${escapeHtml(info.value)}</div>`;
        copyBtnHtml = `<button type="button" class="var-tooltip-link" id="var-tt-copy">Copiar</button>`;
      } else if (info.status === "secret") {
        bodyHtml = `<div class="var-tooltip-val" style="color:var(--var-secret);">Variável secreta — valor protegido (••••••••)</div>`;
      } else {
        bodyHtml = `<div class="var-tooltip-val" style="color:var(--var-missing);">Não preenchida ou não encontrada neste ambiente.</div>`;
      }

      tooltip.innerHTML = `
        <div class="var-tooltip-head">
          <span class="var-tooltip-name ${nameClass}">{{${escapeHtml(info.name)}}}</span>
          <span class="badge neutral">${escapeHtml(info.envName)}</span>
        </div>
        ${bodyHtml}
        <div class="var-tooltip-foot">
          <span>Ctrl+Clique para abrir</span>
          <div style="display:flex;gap:6px;">
            ${copyBtnHtml}
            <button type="button" class="var-tooltip-link" id="var-tt-edit">Editar</button>
          </div>
        </div>
      `;

      const copyBtn = tooltip.querySelector("#var-tt-copy");
      if (copyBtn) {
        copyBtn.addEventListener("click", async () => {
          try {
            await navigator.clipboard.writeText(info.value);
            showToast(`Valor de {{${info.name}}} copiado.`);
          } catch {
            showToast("Não foi possível copiar.");
          }
          hideVariableTooltip(true);
        });
      }

      const editBtn = tooltip.querySelector("#var-tt-edit");
      if (editBtn) {
        editBtn.addEventListener("click", () => {
          openEnvironmentsForActive();
          hideVariableTooltip(true);
        });
      }
    }

    tooltip.classList.remove("hidden");
    const ttRect = tooltip.getBoundingClientRect();
    let left = anchorRect.left;
    if (left + ttRect.width > window.innerWidth - 14) {
      left = Math.max(14, window.innerWidth - ttRect.width - 14);
    }
    let top = anchorRect.bottom + 8;
    if (top + ttRect.height > window.innerHeight - 14) {
      top = Math.max(14, anchorRect.top - ttRect.height - 8);
    }
    tooltip.style.left = `${Math.round(left)}px`;
    tooltip.style.top = `${Math.round(top)}px`;
  }

  function hideVariableTooltip(immediate = false) {
    const tooltip = $("#var-tooltip");
    if (!tooltip) return;
    if (tooltipHideTimer) clearTimeout(tooltipHideTimer);
    if (immediate) {
      tooltip.classList.add("hidden");
      activeTooltipKey = null;
      return;
    }
    tooltipHideTimer = setTimeout(() => {
      tooltip.classList.add("hidden");
      activeTooltipKey = null;
    }, 180);
  }

  function openEnvironmentsForActive() {
    if (workspace.active_environment_id) {
      selectedEnvId = workspace.active_environment_id;
    }
    renderEnvironmentsView();
    switchView("environments");
  }

  function findHoveredVarToken(containerEl, clientX, clientY) {
    const tokens = containerEl.querySelectorAll(".var-token");
    for (const tok of tokens) {
      const rect = tok.getBoundingClientRect();
      if (
        clientX >= rect.left - 2 &&
        clientX <= rect.right + 2 &&
        clientY >= rect.top - 3 &&
        clientY <= rect.bottom + 3
      ) {
        return { name: tok.dataset.var, rect };
      }
    }
    return null;
  }

  function attachVariableHover(interactiveEl, containerEl) {
    if (interactiveEl.dataset.varHoverAttached === "1") return;
    interactiveEl.dataset.varHoverAttached = "1";

    interactiveEl.addEventListener("mousemove", (e) => {
      const hit = findHoveredVarToken(containerEl, e.clientX, e.clientY);
      if (hit && hit.name) {
        interactiveEl.classList.add("var-hover-cursor");
        showVariableTooltip(hit.name, hit.rect);
      } else {
        interactiveEl.classList.remove("var-hover-cursor");
        hideVariableTooltip(false);
      }
    });

    interactiveEl.addEventListener("mouseleave", () => {
      interactiveEl.classList.remove("var-hover-cursor");
      hideVariableTooltip(false);
    });

    interactiveEl.addEventListener("click", (e) => {
      if (e.ctrlKey || e.metaKey) {
        const hit = findHoveredVarToken(containerEl, e.clientX, e.clientY);
        if (hit && hit.name) {
          e.preventDefault();
          hideVariableTooltip(true);
          openEnvironmentsForActive();
        }
      }
    });
  }

  function enhanceVariableInput(inputEl, { mono = false } = {}) {
    if (!inputEl) return;
    if (inputEl.dataset.varEnhanced === "1") {
      if (inputEl._refreshVarHighlight) inputEl._refreshVarHighlight();
      return;
    }
    inputEl.dataset.varEnhanced = "1";
    inputEl.spellcheck = false;

    const wrap = document.createElement("div");
    wrap.className = `var-input-wrap${mono ? " mono-field" : ""}`;
    inputEl.parentNode.insertBefore(wrap, inputEl);

    const backdrop = document.createElement("div");
    backdrop.className = "var-input-backdrop";
    backdrop.setAttribute("aria-hidden", "true");
    const inner = document.createElement("span");
    inner.className = "var-input-backdrop-inner";
    backdrop.appendChild(inner);

    wrap.appendChild(backdrop);
    wrap.appendChild(inputEl);
    inputEl.classList.add("var-input-field");

    const refresh = () => {
      if (!document.body.contains(inputEl)) {
        variableRefreshers.delete(refresh);
        return;
      }
      const val = inputEl.value || "";
      inner.innerHTML = renderVariableTokensInEscaped(escapeHtml(val));
      backdrop.scrollLeft = inputEl.scrollLeft;
    };

    inputEl._refreshVarHighlight = refresh;
    variableRefreshers.add(refresh);

    const syncScroll = () => {
      backdrop.scrollLeft = inputEl.scrollLeft;
    };
    inputEl.addEventListener("input", refresh);
    inputEl.addEventListener("scroll", syncScroll);
    inputEl.addEventListener("keyup", syncScroll);
    inputEl.addEventListener("click", syncScroll);

    attachVariableHover(inputEl, backdrop);
    refresh();
  }

  function refreshAllVariableHighlights() {
    variableRefreshers.forEach((fn) => fn());
    updateBodyEditorHighlight();
  }

  function highlightJson(rawText, { highlightVars = false } = {}) {
    const tokenRegex =
      /("(?:\\u[a-fA-F0-9]{4}|\\[^u]|[^\\"\n])*"(\s*:)?|\b(?:true|false)\b|\bnull\b|-?\d+(?:\.\d+)?(?:[eE][+\-]?\d+)?|[{}\[\],:])/g;
    const renderPiece = (txt) =>
      highlightVars ? renderVariableTokensInEscaped(escapeHtml(txt)) : escapeHtml(txt);
    let result = "";
    let lastIdx = 0;
    let match;
    while ((match = tokenRegex.exec(rawText)) !== null) {
      if (match.index > lastIdx) {
        result += renderPiece(rawText.slice(lastIdx, match.index));
      }
      const token = match[0];
      if (token.startsWith('"')) {
        if (match[2]) {
          const colonIdx = token.lastIndexOf(":");
          const keyPart = token.slice(0, colonIdx);
          const wsAndColon = token.slice(colonIdx);
          const keyTrimmed = keyPart.trimEnd();
          const midSpaces = keyPart.slice(keyTrimmed.length);
          result += `<span class="json-key">${renderPiece(keyTrimmed)}</span>${escapeHtml(midSpaces)}<span class="json-punct">${escapeHtml(wsAndColon)}</span>`;
        } else {
          result += `<span class="json-str">${renderPiece(token)}</span>`;
        }
      } else if (token === "true" || token === "false") {
        result += `<span class="json-bool">${token}</span>`;
      } else if (token === "null") {
        result += `<span class="json-null">${token}</span>`;
      } else if (/^[{}\[\],:]$/.test(token)) {
        result += `<span class="json-punct">${token}</span>`;
      } else {
        result += `<span class="json-num">${escapeHtml(token)}</span>`;
      }
      lastIdx = tokenRegex.lastIndex;
    }
    if (lastIdx < rawText.length) {
      result += renderPiece(rawText.slice(lastIdx));
    }
    return result;
  }

  function updateBodyEditorHighlight() {
    const wrap = $("#req-body-wrap");
    const gqlWrap = $("#gql-editor-wrap");
    const gqlBtn = $("#btn-gql-introspect");
    const textarea = $("#req-body");
    const pre = $("#req-body-highlight");
    if (!wrap || !textarea || !pre) return;

    const checkedBody = $('input[name="body_type"]:checked');
    const btype = checkedBody ? checkedBody.value : "none";
    const isGql = btype === "graphql";
    if (gqlWrap) gqlWrap.classList.toggle("hidden", !isGql);
    if (gqlBtn) gqlBtn.classList.toggle("hidden", !isGql);
    wrap.classList.toggle("hidden", isGql);
    if (isGql) return;

    const text = textarea.value || "";
    const looksLikeJson = btype === "json" || (/^\s*[\{\[]/.test(text) && btype !== "form");
    const hasVars = /\{\{\s*[^{}\s]+\s*\}\}/.test(text);

    const activeHighlight = looksLikeJson || hasVars;
    wrap.classList.toggle("json-mode", activeHighlight);
    if (activeHighlight) {
      const html = looksLikeJson
        ? highlightJson(text, { highlightVars: true })
        : renderVariableTokensInEscaped(escapeHtml(text));
      pre.innerHTML = text.endsWith("\n") ? `${html}\n` : html;
      pre.scrollTop = textarea.scrollTop;
      pre.scrollLeft = textarea.scrollLeft;
    } else {
      pre.textContent = "";
    }
  }

  function renderApiResponse(res) {
    lastResponse = res;
    $("#resp-empty").classList.add("hidden");
    $("#resp-body-pre").classList.remove("hidden");
    $("#btn-copy-response").classList.remove("hidden");

    const statusBadgeClass = res.error
      ? "err"
      : res.status >= 200 && res.status < 300
      ? "ok"
      : res.status >= 400
      ? "err"
      : "warn";

    $("#resp-badges").innerHTML = `
      <span class="badge ${statusBadgeClass}">${escapeHtml(res.status_text)}</span>
      <span class="badge neutral">${res.duration_ms} ms</span>
      <span class="badge neutral">${formatBytes(res.size_bytes)}</span>
    `;

    const banner = $("#resp-banner");
    banner.classList.remove("hidden", "ok", "warn", "err");
    if (res.error) {
      banner.classList.add("err");
      banner.innerHTML = `<strong>${escapeHtml(res.error)}</strong><span>${escapeHtml(res.friendly_hint || "")}</span>`;
    } else if (res.assertions.length && !res.all_assertions_passed) {
      banner.classList.add("warn");
      const failedCount = res.assertions.filter((a) => !a.passed).length;
      banner.innerHTML = `<strong>Atenção nas validações</strong><span>A API respondeu (${escapeHtml(res.status_text)}), mas ${failedCount} validação(ões) não passaram.</span>`;
    } else {
      banner.classList.add(statusBadgeClass === "err" ? "err" : "ok");
      banner.innerHTML = `<strong>${statusBadgeClass === "ok" ? "Tudo certo!" : "Resposta recebida"}</strong><span>${escapeHtml(res.friendly_hint || "")}</span>`;
    }

    const pre = $("#resp-body-pre");
    const extractBar = $("#resp-extract-bar");
    if (res.error) {
      pre.textContent = res.error;
      if (extractBar) extractBar.classList.add("hidden");
    } else if (!res.body) {
      pre.textContent = "(Corpo da resposta vazio)";
      if (extractBar) extractBar.classList.add("hidden");
    } else if (res.is_json) {
      pre.innerHTML = highlightJson(res.body);
      if (extractBar) extractBar.classList.remove("hidden");
    } else {
      pre.textContent = res.body;
      if (extractBar) extractBar.classList.add("hidden");
    }

    // Assertions results
    $("#count-resp-assertions").textContent = res.assertions.length;
    const asWrap = $("#resp-assertions-list");
    if (!res.assertions.length) {
      asWrap.innerHTML = `<p class="muted-text">Nenhuma regra de validação configurada nesta requisição.</p>`;
    } else {
      asWrap.innerHTML = res.assertions
        .map(
          (a) => `
        <div class="assertion-item ${a.passed ? "pass" : "fail"}">
          <div>
            <strong>${escapeHtml(a.description)}</strong>
            <div class="muted-text">Recebido: <code>${escapeHtml(a.actual)}</code> · Esperado: <code>${escapeHtml(a.expected)}</code></div>
          </div>
          <span class="badge ${a.passed ? "ok" : "err"}">${a.passed ? "Passou" : "Falhou"}</span>
        </div>`
        )
        .join("");
    }

    // Headers
    $("#count-resp-headers").textContent = res.headers.length;
    const hWrap = $("#resp-headers-list");
    if (!res.headers.length) {
      hWrap.innerHTML = `<p class="muted-text">Nenhum cabeçalho retornado.</p>`;
    } else {
      hWrap.innerHTML = res.headers
        .map(
          (h) => `
        <div class="resp-header-row">
          <span class="resp-header-key">${escapeHtml(h.key)}</span>
          <span class="mono">${escapeHtml(h.value)}</span>
        </div>`
        )
        .join("");
    }
  }

  function prepareRequestForBackend(req) {
    const out = structuredClone(req);
    if (out.body_type === "graphql") {
      out.body_type = "json";
      if (!["POST", "PUT", "PATCH"].includes(out.method)) {
        out.method = "POST";
      }
    }
    return out;
  }

  async function executeCurrentRequest() {
    if (!currentRequest) return;
    syncRequestInputsToState();

    const btn = $("#btn-send-request");
    btn.disabled = true;
    btn.querySelector(".btn-label").textContent = "Enviando...";

    try {
      const env = getActiveEnvironment();
      let res;
      if (invoke) {
        res = await invoke("execute_api_request", {
          request: prepareRequestForBackend(currentRequest),
          environment: env
        });
      } else {
        showToast("Execute via aplicativo desktop para usar o motor Rust nativo.");
        return;
      }

      renderApiResponse(res);
      addHistoryEntry({
        kind: "api",
        title: currentRequest.name || "Requisição sem nome",
        badge: currentRequest.method,
        target_url: res.resolved_url,
        status_summary: res.error ? res.error : `${res.status_text} · ${res.duration_ms} ms`,
        ok: !res.error && res.status >= 200 && res.status < 400 && res.all_assertions_passed,
        duration_ms: res.duration_ms,
        details_json: JSON.stringify(res)
      });
    } catch (err) {
      showToast(`Erro ao executar requisição: ${err}`);
    } finally {
      btn.disabled = false;
      btn.querySelector(".btn-label").textContent = "Enviar";
    }
  }

  function syncRequestInputsToState() {
    if (!currentRequest) return;
    currentRequest.name = $("#req-name").value.trim() || "Requisição sem nome";
    currentRequest.collection = $("#req-collection").value.trim() || "Geral";
    currentRequest.method = $("#req-method").value;
    currentRequest.url = $("#req-url").value.trim();
    currentRequest.timeout_ms = Math.max(500, Number($("#req-timeout").value) || 10000);
    const checkedBody = $('input[name="body_type"]:checked');
    currentRequest.body_type = checkedBody ? checkedBody.value : "none";
    if (currentRequest.body_type === "graphql") {
      const q = $("#gql-query").value;
      const vRaw = $("#gql-variables").value.trim();
      let vars = undefined;
      if (vRaw) {
        try {
          vars = JSON.parse(vRaw);
        } catch {
          vars = undefined;
        }
      }
      currentRequest.body = JSON.stringify(vars !== undefined ? { query: q, variables: vars } : { query: q }, null, 2);
    } else {
      currentRequest.body = $("#req-body").value;
    }
  }

  function saveCurrentRequest() {
    syncRequestInputsToState();
    const idx = workspace.requests.findIndex((r) => r.id === currentRequest.id);
    if (idx >= 0) {
      workspace.requests[idx] = structuredClone(currentRequest);
    } else {
      workspace.requests.push(structuredClone(currentRequest));
    }
    persistWorkspace();
    renderCollections();
    showToast(`"${currentRequest.name}" salva na coleção.`);
  }

  /* ==================== STRESS TESTING ==================== */
  function renderStressChart(points) {
    const wrap = $("#stress-chart-wrap");
    if (!points.length) {
      wrap.innerHTML = `<div class="empty-state compact"><p>Os gráficos aparecerão ao vivo assim que o teste começar.</p></div>`;
      return;
    }

    const width = 680;
    const height = 210;
    const padL = 42;
    const padR = 44;
    const padT = 18;
    const padB = 28;
    const plotW = width - padL - padR;
    const plotH = height - padT - padB;

    const maxRps = Math.max(5, ...points.map((p) => p.rps));
    const maxLat = Math.max(50, ...points.map((p) => p.p95_ms));
    const maxT = Math.max(1, points[points.length - 1].elapsed_secs);

    const xOf = (t) => padL + (t / maxT) * plotW;
    const yRps = (v) => padT + plotH - (v / maxRps) * plotH;
    const yLat = (v) => padT + plotH - (v / maxLat) * plotH;

    const rpsPath = points.map((p, i) => `${i === 0 ? "M" : "L"}${xOf(p.elapsed_secs).toFixed(1)},${yRps(p.rps).toFixed(1)}`).join(" ");
    const rpsArea = `${rpsPath} L${xOf(points[points.length - 1].elapsed_secs).toFixed(1)},${padT + plotH} L${xOf(points[0].elapsed_secs).toFixed(1)},${padT + plotH} Z`;
    const latPath = points.map((p, i) => `${i === 0 ? "M" : "L"}${xOf(p.elapsed_secs).toFixed(1)},${yLat(p.p95_ms).toFixed(1)}`).join(" ");

    const gridLines = [0, 0.25, 0.5, 0.75, 1]
      .map((f) => {
        const y = padT + plotH * (1 - f);
        return `
          <line x1="${padL}" y1="${y}" x2="${width - padR}" y2="${y}" stroke="var(--border)" stroke-dasharray="3,4" />
          <text x="${padL - 8}" y="${y + 4}" text-anchor="end" font-size="10.5" fill="var(--ink-muted)">${(maxRps * f).toFixed(0)}</text>
          <text x="${width - padR + 8}" y="${y + 4}" text-anchor="start" font-size="10.5" fill="var(--warning)">${(maxLat * f).toFixed(0)}ms</text>
        `;
      })
      .join("");

    wrap.innerHTML = `
      <svg class="chart-svg" viewBox="0 0 ${width} ${height}" preserveAspectRatio="none">
        <defs>
          <linearGradient id="rpsGrad" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="var(--accent)" stop-opacity="0.28"/>
            <stop offset="100%" stop-color="var(--accent)" stop-opacity="0.01"/>
          </linearGradient>
        </defs>
        ${gridLines}
        <path d="${rpsArea}" fill="url(#rpsGrad)" />
        <path d="${rpsPath}" fill="none" stroke="var(--accent)" stroke-width="2.4" stroke-linejoin="round" stroke-linecap="round"/>
        <path d="${latPath}" fill="none" stroke="var(--warning)" stroke-width="2.1" stroke-dasharray="6,3" stroke-linejoin="round" stroke-linecap="round"/>
        <text x="${padL}" y="${height - 6}" font-size="10.5" fill="var(--ink-muted)">0s</text>
        <text x="${width - padR}" y="${height - 6}" text-anchor="end" font-size="10.5" fill="var(--ink-muted)">${maxT.toFixed(1)}s</text>
        <text x="${padL}" y="11" font-size="10.5" font-weight="600" fill="var(--accent)">● RPS</text>
        <text x="${padL + 52}" y="11" font-size="10.5" font-weight="600" fill="var(--warning)">--- p95 (ms)</text>
      </svg>`;
  }

  function renderStatusDistribution(statusCounts, errorSamples = [], notes = []) {
    const wrap = $("#stress-status-dist");
    const entries = Object.entries(statusCounts || {});
    const total = entries.reduce((acc, [, n]) => acc + n, 0);

    if (!total) {
      wrap.innerHTML = `<p class="muted-text">Nenhuma resposta registrada ainda.</p>`;
      return;
    }

    const colorOf = (code) => {
      if (code.startsWith("2")) return "var(--success)";
      if (code.startsWith("3")) return "var(--info)";
      if (code.startsWith("4")) return "var(--warning)";
      return "var(--danger)";
    };

    const barSegs = entries
      .map(([code, count]) => {
        const pct = (count / total) * 100;
        return `<div style="width:${pct.toFixed(2)}%;background:${colorOf(code)}" title="HTTP ${code}: ${count} (${pct.toFixed(1)}%)"></div>`;
      })
      .join("");

    const chips = entries
      .map(
        ([code, count]) => `
      <div class="status-chip">
        <span style="width:9px;height:9px;border-radius:50%;background:${colorOf(code)};display:inline-block;"></span>
        <strong>${code === "ERR" ? "Erro de rede" : `HTTP ${code}`}</strong>
        <span class="mono">${count} (${((count / total) * 100).toFixed(1)}%)</span>
      </div>`
      )
      .join("");

    const notesHtml = notes.length
      ? `<div style="display:flex;flex-direction:column;gap:4px;margin-top:4px;">${notes
          .map((n) => `<span class="muted-text">• ${escapeHtml(n)}</span>`)
          .join("")}</div>`
      : "";

    const errHtml = errorSamples.length
      ? `<div class="muted-text" style="color:var(--danger);">Amostras de erro: ${errorSamples.map(escapeHtml).join(" · ")}</div>`
      : "";

    wrap.innerHTML = `
      <div class="status-bar-track">${barSegs}</div>
      <div class="status-chips">${chips}</div>
      ${notesHtml}
      ${errHtml}
    `;
  }

  function updateStressKpis(data) {
    const total = data.total_requests || 0;
    const okPct = total ? ((data.success_requests / total) * 100).toFixed(1) : "0.0";
    $("#kpi-rps").textContent = `${(data.current_rps ?? data.rps ?? 0).toFixed(1)}/s`;
    $("#kpi-vus").textContent = `${data.active_vus ?? data.vus ?? 0} usuários virtuais`;
    $("#kpi-total").textContent = total.toLocaleString("pt-BR");
    $("#kpi-success").textContent = `${okPct}% sucesso (${data.failed_requests || 0} falhas)`;
    $("#kpi-p95").textContent = `${(data.p95_ms || 0).toFixed(0)} ms`;
    $("#kpi-avg").textContent = `Média: ${(data.avg_ms || 0).toFixed(0)} ms`;
    $("#kpi-p99").textContent = `${(data.p99_ms || 0).toFixed(0)} ms`;
    $("#kpi-p50").textContent = `Mediana p50: ${(data.p50_ms || 0).toFixed(0)} ms`;
  }

  async function startStressTest() {
    if (!invoke) {
      showToast("Inicie o aplicativo via Tauri (`cargo tauri dev`) para rodar testes de estresse.");
      return;
    }
    const url = $("#stress-url").value.trim();
    if (!url) {
      showToast("Informe a URL do endpoint que deseja testar.");
      return;
    }

    const sourceId = $("#stress-source-select").value;
    const baseReq =
      workspace.requests.find((r) => r.id === sourceId) ||
      (currentRequest ? structuredClone(currentRequest) : createBlankRequest());

    const reqForLoad = {
      ...structuredClone(baseReq),
      method: $("#stress-method").value,
      url
    };
    if (stressDiscoveredBody && ["POST", "PUT", "PATCH"].includes(reqForLoad.method)) {
      reqForLoad.body_type = "json";
      reqForLoad.body = stressDiscoveredBody;
    }

    const maxP95 = Number($("#stress-max-p95").value);
    const maxErr = Number($("#stress-max-err").value);

    const config = {
      name: $("#stress-name").value.trim() || "Teste de Estresse",
      request: reqForLoad,
      profile: stressProfile,
      vus: Math.max(1, Number($("#stress-vus").value) || 10),
      duration_secs: Math.max(2, Number($("#stress-duration").value) || 10),
      ramp_up_secs: Math.max(0, Number($("#stress-rampup").value) || 0),
      think_time_ms: Math.max(0, Number($("#stress-think").value) || 0),
      max_p95_ms: Number.isFinite(maxP95) && maxP95 > 0 ? maxP95 : null,
      max_error_rate_pct: Number.isFinite(maxErr) && maxErr >= 0 ? maxErr : null
    };

    stressRunning = true;
    stressTimeline = [];
    lastStressSummary = null;

    $("#btn-start-stress").classList.add("hidden");
    $("#btn-stop-stress").classList.remove("hidden");
    $("#stress-running-pill").classList.remove("hidden");
    $("#stress-progress-card").classList.remove("hidden");
    $("#stress-verdict-banner").classList.add("hidden");
    $("#btn-export-stress-pdf").classList.add("hidden");
    $("#btn-export-stress-json").classList.add("hidden");
    $("#btn-export-stress-html").classList.add("hidden");
    $("#stress-progress-fill").style.width = "2%";
    $("#stress-progress-pct").textContent = "0%";
    $("#stress-progress-label").textContent = `Executando "${config.name}" com ${config.vus} VUs...`;

    try {
      const summary = await invoke("start_load_test", {
        config,
        environment: getActiveEnvironment()
      });

      lastStressSummary = summary;
      updateStressKpis(summary);
      renderStressChart(summary.timeline || stressTimeline);
      renderStatusDistribution(summary.status_counts, summary.error_samples, summary.threshold_notes);

      $("#stress-progress-fill").style.width = "100%";
      $("#stress-progress-pct").textContent = "100%";
      $("#stress-progress-label").textContent = summary.aborted
        ? "Teste interrompido manualmente."
        : `Concluído em ${summary.duration_secs}s · ${formatBytes(summary.bytes_received)} trafegados.`;

      const verdict = $("#stress-verdict-banner");
      verdict.classList.remove("hidden", "ok", "warn", "err");
      if (summary.aborted) {
        verdict.classList.add("warn");
        verdict.innerHTML = `<strong>Teste interrompido</strong><span>Foram registradas ${summary.total_requests} requisições antes da parada.</span>`;
      } else if (summary.thresholds_passed) {
        verdict.classList.add("ok");
        verdict.innerHTML = `<strong>SLA Aprovado!</strong><span>Sua API sustentou ${summary.rps} req/s com p95 em ${summary.p95_ms} ms e ${summary.error_rate_pct}% de falhas.</span>`;
      } else {
        verdict.classList.add("err");
        verdict.innerHTML = `<strong>SLA Reprovado — Atenção ao gargalo</strong><span>${escapeHtml(summary.threshold_notes.join(" · "))}</span>`;
      }

      $("#btn-export-stress-pdf").classList.remove("hidden");
      $("#btn-export-stress-json").classList.remove("hidden");
      $("#btn-export-stress-html").classList.remove("hidden");

      addHistoryEntry({
        kind: "load",
        title: summary.name,
        badge: `${summary.vus} VUs`,
        target_url: summary.resolved_url,
        status_summary: `${summary.rps} req/s · p95 ${summary.p95_ms} ms · ${summary.error_rate_pct}% erro`,
        ok: summary.thresholds_passed && !summary.aborted,
        duration_ms: Math.round(summary.duration_secs * 1000),
        details_json: JSON.stringify(summary)
      });

      showToast("Teste de estresse finalizado!");
    } catch (err) {
      showToast(`Erro no teste de estresse: ${err}`);
    } finally {
      stressRunning = false;
      $("#btn-start-stress").classList.remove("hidden");
      $("#btn-stop-stress").classList.add("hidden");
      $("#stress-running-pill").classList.add("hidden");
    }
  }

  async function downloadFile(filename, content, mime) {
    if (invoke) {
      try {
        const savedPath = await invoke("save_export_text", {
          exportDir: workspace.export_dir || "",
          filename,
          content
        });
        showToast(`Salvo em: ${savedPath}`, {
          label: "Abrir arquivo",
          onClick: () => invoke("open_path_in_os", { path: savedPath })
        });
        return;
      } catch (err) {
        showToast(`Erro ao salvar exportação: ${err}`);
        return;
      }
    }
    const blob = new Blob([content], { type: mime });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    a.remove();
    URL.revokeObjectURL(url);
  }

  function buildStressHtmlReport(s) {
    return `<!DOCTYPE html>
<html lang="pt-BR">
<head><meta charset="UTF-8"><title>Relatório Pulse — ${escapeHtml(s.name)}</title>
<style>
  body{font-family:system-ui,sans-serif;background:#f7f4ef;color:#221f1c;padding:32px;max-width:900px;margin:auto}
  .card{background:#fff;border:1px solid #e5ddd1;border-radius:14px;padding:20px;margin-bottom:16px}
  .grid{display:grid;grid-template-columns:repeat(4,1fr);gap:12px}
  .kpi strong{font-size:22px;display:block;margin-top:4px}
  .ok{color:#2a7f56}.err{color:#c63f38}
</style></head>
<body>
  <div class="card">
    <h1>Pulse — Relatório de Teste de Estresse</h1>
    <p><strong>${escapeHtml(s.name)}</strong> · ${escapeHtml(s.method)} <code>${escapeHtml(s.resolved_url)}</code></p>
    <p>Data: ${escapeHtml(formatTime(s.timestamp))} · Duração: ${s.duration_secs}s · VUs: ${s.vus}</p>
    <p class="${s.thresholds_passed ? "ok" : "err"}"><strong>${s.thresholds_passed ? "SLA Aprovado" : "SLA Reprovado"}</strong> — ${escapeHtml(s.threshold_notes.join(" | "))}</p>
  </div>
  <div class="grid">
    <div class="card kpi"><span>Vazão</span><strong>${s.rps} req/s</strong></div>
    <div class="card kpi"><span>Total</span><strong>${s.total_requests}</strong></div>
    <div class="card kpi"><span>Latência p95</span><strong>${s.p95_ms} ms</strong></div>
    <div class="card kpi"><span>Taxa de Erro</span><strong>${s.error_rate_pct}%</strong></div>
  </div>
  <div class="card">
    <h3>Latências detalhadas</h3>
    <p>Min: ${s.min_ms} ms · Média: ${s.avg_ms} ms · p50: ${s.p50_ms} ms · p95: ${s.p95_ms} ms · p99: ${s.p99_ms} ms · Máx: ${s.max_ms} ms</p>
  </div>
</body></html>`;
  }

  /* ==================== ENDPOINT DISCOVERY ==================== */
  function formatDiscoveredEndpointUrl(resolvedBase, path) {
    const activeEnv = getActiveEnvironment();
    const baseVar = activeEnv?.variables?.find((v) => v.enabled && v.key.trim() === "base_url");
    const cleanPath = path.startsWith("/") ? path : `/${path}`;
    if (baseVar && baseVar.value && baseVar.value.replace(/\/+$/, "") === resolvedBase.replace(/\/+$/, "")) {
      return `{{base_url}}${cleanPath}`;
    }
    return `${resolvedBase.replace(/\/+$/, "")}${cleanPath}`;
  }

  function renderDiscoveryList(mode, endpoints, resolvedBase, filterText = "") {
    const listEl = $(`#${mode}-discovery-list`);
    const q = filterText.trim().toLowerCase();
    const filtered = endpoints.filter(
      (ep) =>
        !q ||
        ep.path.toLowerCase().includes(q) ||
        ep.method.toLowerCase().includes(q) ||
        (ep.summary || "").toLowerCase().includes(q)
    );

    if (!filtered.length) {
      listEl.innerHTML = `<p class="muted-text" style="padding:6px 2px;">${
        endpoints.length ? "Nenhum endpoint corresponde ao filtro." : "Nenhum endpoint listado."
      }</p>`;
      return;
    }

    listEl.innerHTML = filtered
      .map(
        (ep, idx) => `
      <button type="button" class="discovery-item" data-ep-idx="${idx}">
        <span class="method-pill method-${escapeHtml(ep.method)}">${escapeHtml(ep.method)}</span>
        <div class="discovery-item-main">
          <span class="discovery-item-path">${escapeHtml(ep.path)}</span>
          ${ep.summary ? `<span class="discovery-item-summary">${escapeHtml(ep.summary)}</span>` : ""}
        </div>
      </button>`
      )
      .join("");

    listEl.querySelectorAll(".discovery-item").forEach((btn) => {
      btn.addEventListener("click", () => {
        const ep = filtered[Number(btn.dataset.epIdx)];
        if (!ep) return;
        const fullUrl = formatDiscoveredEndpointUrl(resolvedBase, ep.path);

        if (mode === "api") {
          if (!currentRequest) currentRequest = createBlankRequest();
          currentRequest.method = ep.method;
          currentRequest.url = fullUrl;
          if (ep.summary) currentRequest.name = ep.summary.slice(0, 48);
          if (ep.sample_body && ["POST", "PUT", "PATCH"].includes(ep.method)) {
            currentRequest.body_type = "json";
            currentRequest.body = ep.sample_body;
          }
          renderApiForm();
          $(`#api-discovery-panel`).classList.add("hidden");
          showToast(`Endpoint ${ep.method} ${ep.path} selecionado.`);
        } else if (mode === "stress") {
          $("#stress-method").value = ["GET", "POST", "PUT", "PATCH", "DELETE"].includes(ep.method)
            ? ep.method
            : "GET";
          $("#stress-url").value = fullUrl;
          $("#stress-name").value = `Estresse — ${ep.method} ${ep.path}`;
          stressDiscoveredBody = ep.sample_body || null;
          refreshAllVariableHighlights();
          $(`#stress-discovery-panel`).classList.add("hidden");
          showToast(`Alvo atualizado para ${ep.method} ${ep.path}.`);
        } else {
          $("#sec-method").value = ["GET", "POST", "PUT", "PATCH", "DELETE"].includes(ep.method)
            ? ep.method
            : "GET";
          $("#sec-url").value = fullUrl;
          refreshAllVariableHighlights();
          $(`#sec-discovery-panel`).classList.add("hidden");
          showToast(`Endpoint ${ep.method} ${ep.path} selecionado para auditoria.`);
        }
      });
    });
  }

  async function runEndpointDiscovery(mode) {
    if (!invoke) {
      showToast("Inicie o Pulse via Tauri para buscar endpoints da base URL.");
      return;
    }
    const panel = $(`#${mode}-discovery-panel`);
    const baseInput = $(`#${mode}-discovery-base`);
    const sourceBadge = $(`#${mode}-discovery-source`);
    const noteEl = $(`#${mode}-discovery-note`);
    const filterEl = $(`#${mode}-discovery-filter`);
    const listEl = $(`#${mode}-discovery-list`);
    const runBtn = $(`#btn-${mode}-discover-run`);

    panel.classList.remove("hidden");
    const rawTarget = (baseInput.value || "").trim() || "{{base_url}}";
    sourceBadge.textContent = "Buscando...";
    sourceBadge.className = "badge neutral";
    noteEl.textContent = "Consultando OpenAPI/Swagger e índice da API...";
    listEl.innerHTML = "";
    filterEl.classList.add("hidden");
    runBtn.disabled = true;

    try {
      const res = await invoke("discover_endpoints", {
        baseUrl: rawTarget,
        environment: getActiveEnvironment()
      });
      discoveryCache[mode] = { endpoints: res.endpoints, baseUrl: res.base_url };
      sourceBadge.textContent = res.endpoints.length
        ? `${res.source_label} · ${res.endpoints.length}`
        : res.source_label;
      sourceBadge.className = `badge ${res.endpoints.length ? "ok" : "warn"}`;
      noteEl.textContent = res.note;
      filterEl.value = "";
      filterEl.classList.toggle("hidden", res.endpoints.length === 0);
      renderDiscoveryList(mode, res.endpoints, res.base_url);
    } catch (err) {
      sourceBadge.textContent = "Erro na busca";
      sourceBadge.className = "badge err";
      noteEl.textContent = String(err);
    } finally {
      runBtn.disabled = false;
    }
  }

  /* ==================== SECURITY AUDIT ==================== */
  const SEV_META = {
    critical: { label: "Crítico", cls: "err" },
    high: { label: "Alto", cls: "err" },
    medium: { label: "Médio", cls: "warn" },
    low: { label: "Baixo", cls: "neutral" },
    ok: { label: "Aprovado", cls: "ok" }
  };

  function renderSecurityTargetsList() {
    const listEl = $("#sec-targets-list");
    const countBadge = $("#sec-multi-count");
    const selectBar = $("#sec-multi-select-bar");
    const runBtn = $("#btn-run-security");
    if (!listEl) return;

    const selectedCount = secTargets.filter((t) => t.selected).length;
    countBadge.textContent = `${selectedCount} selecionado(s)`;
    countBadge.className = `badge ${selectedCount > 0 ? "ok" : "neutral"}`;
    selectBar.classList.toggle("hidden", secTargets.length === 0);

    if (selectedCount > 1) {
      runBtn.textContent = `Auditar ${selectedCount} Endpoints em Paralelo`;
    } else if (selectedCount === 1) {
      runBtn.textContent = "Auditar 1 Endpoint Selecionado";
    } else {
      runBtn.textContent = "Executar Auditoria neste Endpoint";
    }

    if (!secTargets.length) {
      listEl.innerHTML = "";
      return;
    }

    listEl.innerHTML = secTargets
      .map(
        (t, idx) => `
      <div class="sec-target-row" data-t-idx="${idx}">
        <input type="checkbox" class="sec-t-chk" ${t.selected ? "checked" : ""} />
        <span class="method-pill method-${escapeHtml(t.method)}">${escapeHtml(t.method)}</span>
        <span class="sec-target-url" title="${escapeHtml(t.url)}">${escapeHtml(t.url)}</span>
        <button type="button" class="row-del sec-t-del" style="width:22px;height:22px;font-size:14px;" title="Remover">×</button>
      </div>`
      )
      .join("");

    listEl.querySelectorAll(".sec-target-row").forEach((row) => {
      const idx = Number(row.dataset.tIdx);
      row.querySelector(".sec-t-chk").addEventListener("change", (e) => {
        secTargets[idx].selected = e.target.checked;
        renderSecurityTargetsList();
      });
      row.querySelector(".sec-t-del").addEventListener("click", () => {
        secTargets.splice(idx, 1);
        renderSecurityTargetsList();
      });
    });
  }

  function addSecurityTargetUnique(target) {
    const key = `${target.method.toUpperCase()}|${target.url.trim()}`;
    const existing = secTargets.find((t) => `${t.method.toUpperCase()}|${t.url.trim()}` === key);
    if (existing) {
      existing.selected = true;
      return false;
    }
    secTargets.push({
      id: uid("st"),
      name: target.name || `${target.method.toUpperCase()} ${target.url}`,
      method: target.method.toUpperCase(),
      url: target.url.trim(),
      body_type: target.body_type || "none",
      body: target.body || "",
      selected: true
    });
    return true;
  }

  function renderSecurityFindings() {
    const listWrap = $("#sec-findings-list");
    let entries = [];

    if (lastBatchSecurity && secBatchSelectedIdx === -1) {
      lastBatchSecurity.reports.forEach((rep) => {
        rep.findings.forEach((f) => {
          entries.push({ ...f, _routeLabel: `${rep.method} ${rep.target_url}` });
        });
      });
      const rank = { critical: 0, high: 1, medium: 2, low: 3, ok: 4 };
      entries.sort((a, b) => (rank[a.severity] ?? 5) - (rank[b.severity] ?? 5));
    } else if (lastSecurityReport) {
      entries = lastSecurityReport.findings.map((f) => ({
        ...f,
        _routeLabel: `${lastSecurityReport.method} ${lastSecurityReport.target_url}`
      }));
    } else {
      return;
    }

    const items = entries.filter((f) => {
      if (secFilter === "issues") return f.severity !== "ok";
      if (secFilter === "high") return f.severity === "critical" || f.severity === "high";
      if (secFilter === "ok") return f.severity === "ok";
      return true;
    });

    if (!items.length) {
      listWrap.innerHTML = `<div class="card empty-state compact"><p>Nenhum item nesta categoria de filtro.</p></div>`;
      return;
    }

    const showRouteOnCards = Boolean(lastBatchSecurity && secBatchSelectedIdx === -1);
    listWrap.innerHTML = items
      .map((f) => {
        const meta = SEV_META[f.severity] || SEV_META.low;
        return `
        <div class="card sec-finding-card sev-${escapeHtml(f.severity)}">
          <div class="sec-finding-head">
            <span class="sec-finding-title">${escapeHtml(f.title)}</span>
            <div class="resp-badges">
              <span class="badge neutral">${escapeHtml(f.owasp_ref)}</span>
              <span class="badge ${meta.cls}">${meta.label}</span>
            </div>
          </div>
          ${showRouteOnCards ? `<div class="sec-finding-route">Rota: ${escapeHtml(f._routeLabel)}</div>` : ""}
          <p class="muted-text" style="color:var(--ink-secondary);">${escapeHtml(f.description)}</p>
          <div class="sec-evidence">${escapeHtml(f.evidence)}</div>
          ${
            f.severity !== "ok"
              ? `<div class="sec-remediation"><strong>Como corrigir:</strong> ${escapeHtml(f.remediation)}</div>`
              : ""
          }
        </div>`;
      })
      .join("");
  }

  function lookupJsonPathJS(root, path) {
    const clean = String(path || "").trim().replace(/^\$\.?/, "");
    if (!clean) return root;
    let cur = root;
    for (const part of clean.split(".")) {
      if (!part) continue;
      if (cur == null) return undefined;
      cur = Array.isArray(cur) && /^\d+$/.test(part) ? cur[Number(part)] : cur[part];
    }
    return cur;
  }

  function extractVariableFromLastResponse() {
    if (!lastResponse || !lastResponse.is_json || !lastResponse.body) {
      showToast("Envie uma requisição com resposta JSON primeiro.");
      return;
    }
    const jsonPath = $("#extract-json-path").value.trim();
    const varName = $("#extract-var-name").value.trim();
    const isSecret = $("#extract-var-secret").checked;
    if (!jsonPath || !varName) {
      showToast("Informe o campo JSON e o nome da variável de destino.");
      return;
    }

    let parsed;
    try {
      parsed = JSON.parse(lastResponse.body);
    } catch {
      showToast("A resposta atual não é um JSON válido.");
      return;
    }

    const found = lookupJsonPathJS(parsed, jsonPath);
    if (found === undefined) {
      showToast(`Campo "${jsonPath}" não encontrado na resposta JSON.`);
      return;
    }
    const strVal = typeof found === "object" && found !== null ? JSON.stringify(found) : String(found);

    let env = getActiveEnvironment();
    if (!env) {
      env = {
        id: uid("env"),
        name: "Padrão",
        variables: [],
        tls: { enabled: false, cert_filename: "", cert_pem: "", key_filename: "", key_pem: "", ca_filename: "", ca_pem: "", accept_invalid_certs: false }
      };
      workspace.environments.push(env);
      workspace.active_environment_id = env.id;
      selectedEnvId = env.id;
    }

    const existing = env.variables.find((v) => v.key.trim() === varName);
    if (existing) {
      existing.value = strVal;
      existing.enabled = true;
      if (isSecret) existing.is_secret = true;
    } else {
      env.variables.push({ key: varName, value: strVal, is_secret: isSecret, enabled: true });
    }

    persistWorkspace();
    renderTopEnvSelect();
    renderEnvironmentsView();
    refreshAllVariableHighlights();
    showToast(
      isSecret
        ? `Variável secreta {{${varName}}} salva no ambiente "${env.name}".`
        : `Variável {{${varName}}} = "${strVal.slice(0, 40)}" salva em "${env.name}".`
    );
  }

  async function runCollectionSuite(colName) {
    if (!invoke) {
      showToast("Inicie via Tauri para executar a coleção.");
      return;
    }
    const items = workspace.requests.filter(
      (r) => ((r.collection || "Geral").trim() || "Geral") === colName
    );
    if (!items.length) return;

    const modal = $("#runner-modal");
    const listEl = $("#runner-results-list");
    const pillsEl = $("#runner-summary-pills");
    $("#runner-modal-title").textContent = `Coleção: ${colName}`;
    $("#runner-modal-sub").textContent = `Executando ${items.length} requisição(ões) em sequência...`;
    pillsEl.innerHTML = "";
    listEl.innerHTML = items
      .map(
        (r, i) => `
      <div class="runner-item" id="runner-row-${i}">
        <div style="display:flex;align-items:center;gap:8px;min-width:0;">
          <span class="method-pill method-${escapeHtml(r.method)}">${escapeHtml(r.method)}</span>
          <strong style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${escapeHtml(r.name)}</strong>
        </div>
        <span class="badge neutral">Aguardando...</span>
      </div>`
      )
      .join("");
    modal.classList.remove("hidden");

    const env = getActiveEnvironment();
    let passed = 0;
    let failed = 0;
    let totalMs = 0;

    for (let i = 0; i < items.length; i++) {
      const req = items[i];
      const row = $(`#runner-row-${i}`);
      if (row) {
        row.querySelector(".badge").textContent = "Executando...";
      }
      try {
        const res = await invoke("execute_api_request", { request: req, environment: env });
        totalMs += res.duration_ms || 0;
        const ok = !res.error && res.status >= 200 && res.status < 400 && res.all_assertions_passed;
        if (ok) passed++;
        else failed++;

        const failedAssertions = (res.assertions || []).filter((a) => !a.passed).length;
        const detail = res.error
          ? res.error
          : `${res.status_text} · ${res.duration_ms} ms${
              res.assertions.length ? ` · ${res.assertions.length - failedAssertions}/${res.assertions.length} validações` : ""
            }`;
        if (row) {
          row.classList.add(ok ? "ok" : "fail");
          row.innerHTML = `
            <div style="min-width:0;">
              <div style="display:flex;align-items:center;gap:8px;">
                <span class="method-pill method-${escapeHtml(req.method)}">${escapeHtml(req.method)}</span>
                <strong>${escapeHtml(req.name)}</strong>
              </div>
              <div class="muted-text" style="font-size:11.5px;margin-top:2px;">${escapeHtml(detail)}</div>
            </div>
            <span class="badge ${ok ? "ok" : "err"}">${ok ? "Passou" : "Falhou"}</span>`;
        }
      } catch (err) {
        failed++;
        if (row) {
          row.classList.add("fail");
          row.querySelector(".badge").className = "badge err";
          row.querySelector(".badge").textContent = String(err);
        }
      }
    }

    $("#runner-modal-sub").textContent = `Execução concluída em ${totalMs} ms.`;
    pillsEl.innerHTML = `
      <span class="badge ok">Aprovadas: ${passed}</span>
      <span class="badge ${failed ? "err" : "neutral"}">Falhas: ${failed}</span>
      <span class="badge neutral">Total: ${items.length}</span>
    `;

    addHistoryEntry({
      kind: "api",
      title: `Coleção "${colName}" (${items.length} reqs)`,
      badge: `${passed}/${items.length} OK`,
      target_url: colName,
      status_summary: `${passed} aprovada(s) · ${failed} falha(s) · ${totalMs} ms`,
      ok: failed === 0,
      duration_ms: totalMs,
      details_json: JSON.stringify({ collection: colName, passed, failed, totalMs })
    });
  }

  function renderSecurityReport(report, { fromBatch = false } = {}) {
    if (!fromBatch) {
      lastBatchSecurity = null;
      $("#sec-batch-endpoints-card").classList.add("hidden");
    }
    lastSecurityReport = report;
    $("#sec-empty-card").classList.add("hidden");
    $("#sec-report-area").classList.remove("hidden");

    $("#sec-score-num").textContent = report.score;
    $("#sec-grade-label").textContent = report.grade_label;
    $("#sec-report-title").textContent = `${report.method} — ${report.grade_label} (${report.score}/100)`;
    $("#sec-report-url").textContent = report.target_url;
    $("#sec-duration-label").textContent = `${report.total_checks} verificações em ${report.duration_ms} ms`;

    const ring = $("#sec-ring-fg");
    const circumference = 289;
    ring.style.strokeDashoffset = String(circumference - (circumference * report.score) / 100);
    ring.style.stroke =
      report.score >= 85
        ? "var(--success)"
        : report.score >= 65
        ? "var(--info)"
        : report.score >= 40
        ? "var(--warning)"
        : "var(--danger)";

    $("#sec-severity-pills").innerHTML = `
      <span class="badge ${report.critical_count ? "err" : "neutral"}">Crítico: ${report.critical_count}</span>
      <span class="badge ${report.high_count ? "err" : "neutral"}">Alto: ${report.high_count}</span>
      <span class="badge ${report.medium_count ? "warn" : "neutral"}">Médio: ${report.medium_count}</span>
      <span class="badge neutral">Baixo: ${report.low_count}</span>
      <span class="badge ok">Aprovados: ${report.passed_checks}</span>
    `;

    renderSecurityFindings();
  }

  function renderBatchSecuritySummary(batch) {
    lastBatchSecurity = batch;
    secBatchSelectedIdx = -1;
    lastSecurityReport = batch.reports[0] || null;
    $("#sec-empty-card").classList.add("hidden");
    $("#sec-report-area").classList.remove("hidden");
    $("#sec-batch-endpoints-card").classList.remove("hidden");

    const showConsolidatedHeader = () => {
      $("#sec-report-title").textContent = `Auditoria Múltipla (${batch.total_endpoints} endpoints) — Média ${batch.average_score}/100`;
      $("#sec-report-url").textContent = `${batch.base_url} (${batch.source_label})`;
      $("#sec-score-num").textContent = batch.average_score;
      $("#sec-grade-label").textContent = batch.grade_label;
      $("#sec-duration-label").textContent = `${batch.total_endpoints} endpoints auditados em ${batch.duration_ms} ms`;
      const ring = $("#sec-ring-fg");
      ring.style.strokeDashoffset = String(289 - (289 * batch.average_score) / 100);
      ring.style.stroke =
        batch.average_score >= 85
          ? "var(--success)"
          : batch.average_score >= 65
          ? "var(--info)"
          : batch.average_score >= 40
          ? "var(--warning)"
          : "var(--danger)";
      $("#sec-severity-pills").innerHTML = `
        <span class="badge ${batch.critical_total ? "err" : "neutral"}">Crítico: ${batch.critical_total}</span>
        <span class="badge ${batch.high_total ? "err" : "neutral"}">Alto: ${batch.high_total}</span>
        <span class="badge ${batch.medium_total ? "warn" : "neutral"}">Médio: ${batch.medium_total}</span>
        <span class="badge neutral">Baixo: ${batch.low_total}</span>
        <span class="badge ok">Aprovados: ${batch.passed_total}</span>
      `;
    };

    const listEl = $("#sec-batch-endpoints-list");
    listEl.innerHTML =
      `<button type="button" class="batch-ep-chip active" data-batch-idx="-1">
        <strong>Todos (${batch.total_endpoints})</strong>
        <span class="badge ${batch.average_score >= 85 ? "ok" : batch.average_score >= 60 ? "warn" : "err"}">${batch.average_score}</span>
      </button>` +
      batch.reports
        .map(
          (r, i) => `
        <button type="button" class="batch-ep-chip" data-batch-idx="${i}">
          <span class="method-pill method-${escapeHtml(r.method)}">${escapeHtml(r.method)}</span>
          <span class="mono">${escapeHtml(r.name.replace(/^[A-Z]+\s+/, ""))}</span>
          <span class="badge ${r.score >= 85 ? "ok" : r.score >= 60 ? "warn" : "err"}">${r.score}</span>
        </button>`
        )
        .join("");

    listEl.querySelectorAll(".batch-ep-chip").forEach((btn) => {
      btn.addEventListener("click", () => {
        const idx = Number(btn.dataset.batchIdx);
        secBatchSelectedIdx = idx;
        listEl.querySelectorAll(".batch-ep-chip").forEach((c) => c.classList.toggle("active", c === btn));
        if (idx === -1) {
          showConsolidatedHeader();
          renderSecurityFindings();
        } else {
          renderSecurityReport(batch.reports[idx], { fromBatch: true });
        }
      });
    });

    showConsolidatedHeader();
    renderSecurityFindings();
  }

  function buildBatchSecurityHtmlReport(b) {
    const summaryRows = b.reports
      .map(
        (r) =>
          `<tr><td><strong>${escapeHtml(r.method)}</strong></td><td><code>${escapeHtml(r.target_url)}</code></td><td><strong>${r.score}/100</strong> (${escapeHtml(r.grade_label)})</td><td>${r.critical_count}</td><td>${r.high_count}</td><td>${r.medium_count}</td><td>${r.passed_checks}</td></tr>`
      )
      .join("");

    const detailSections = b.reports
      .map((r) => {
        const findingsHtml = r.findings
          .map(
            (f) => `
          <div class="finding ${f.severity !== "ok" ? "issue" : "ok"}">
            <strong>[${escapeHtml((SEV_META[f.severity]?.label || f.severity).toUpperCase())}] ${escapeHtml(f.title)}</strong>
            <span style="float:right;font-size:12px;color:#625b53">${escapeHtml(f.owasp_ref)}</span>
            <p>${escapeHtml(f.description)}</p>
            <p><strong>Rota testada:</strong> <code>${escapeHtml(r.method)} ${escapeHtml(r.target_url)}</code></p>
            <p><strong>Evidência:</strong> <code>${escapeHtml(f.evidence)}</code></p>
            ${f.severity !== "ok" ? `<p><strong>Sugestão de correção:</strong> ${escapeHtml(f.remediation)}</p>` : ""}
          </div>`
          )
          .join("");
        return `<div class="card"><h2>${escapeHtml(r.method)} <code>${escapeHtml(r.target_url)}</code> — ${r.score}/100 (${escapeHtml(r.grade_label)})</h2>${findingsHtml}</div>`;
      })
      .join("");

    return `<!DOCTYPE html>
<html lang="pt-BR">
<head><meta charset="UTF-8"><title>Auditoria Consolidada Pulse — ${escapeHtml(b.base_url)}</title>
<style>
  body{font-family:system-ui,sans-serif;background:#f7f4ef;color:#221f1c;padding:32px;max-width:980px;margin:auto}
  .card{background:#fff;border:1px solid #e5ddd1;border-radius:12px;padding:18px 22px;margin-bottom:14px}
  .finding{border:1px solid #e5ddd1;border-radius:10px;padding:12px 14px;margin-top:10px;background:#faf8f4}
  .finding.issue{border-left:4px solid #c63f38}.finding.ok{border-left:4px solid #2a7f56}
  table{width:100%;border-collapse:collapse;font-size:13px}th,td{padding:8px;border-bottom:1px solid #e5ddd1;text-align:left}
  code{background:#f0ebe3;padding:2px 6px;border-radius:5px}
</style></head>
<body>
  <div class="card">
    <h1>Pulse — Relatório Consolidado de Segurança (${b.total_endpoints} Endpoints)</h1>
    <p><strong>Alvo:</strong> <code>${escapeHtml(b.base_url)}</code> (${escapeHtml(b.source_label)}) · Data: ${escapeHtml(formatTime(b.timestamp))}</p>
    <p><strong>Nota Média:</strong> ${b.average_score}/100 (${escapeHtml(b.grade_label)}) · Crítico: ${b.critical_total} · Alto: ${b.high_total} · Médio: ${b.medium_total} · Baixo: ${b.low_total} · Aprovados: ${b.passed_total}</p>
    <table>
      <thead><tr><th>Método</th><th>Rota</th><th>Nota</th><th>Crít.</th><th>Alto</th><th>Méd.</th><th>OK</th></tr></thead>
      <tbody>${summaryRows}</tbody>
    </table>
  </div>
  ${detailSections}
</body></html>`;
  }

  function buildBatchSecurityMarkdown(batch) {
    const lines = [
      `# Relatório Consolidado de Segurança (Lote) — Pulse`,
      ``,
      `- **Base URL:** \`${batch.base_url}\``,
      `- **Fonte dos endpoints:** ${batch.source_label}`,
      `- **Endpoints auditados:** ${batch.total_endpoints}`,
      `- **Nota média:** **${batch.average_score}/100 (${batch.grade_label})**`,
      `- **Data:** ${formatTime(batch.timestamp)}`,
      ``,
      `| Crítico | Alto | Médio | Baixo | Aprovados |`,
      `| :---: | :---: | :---: | :---: | :---: |`,
      `| ${batch.critical_total} | ${batch.high_total} | ${batch.medium_total} | ${batch.low_total} | ${batch.passed_total} |`,
      ``,
      `---`,
      ``
    ];
    batch.reports.forEach((rep) => {
      lines.push(buildSecurityMarkdownReport(rep), `---`, ``);
    });
    return lines.join("\n");
  }

  function buildSecurityMarkdownReport(r) {
    const issues = r.findings.filter((f) => f.severity !== "ok");
    const passed = r.findings.filter((f) => f.severity === "ok");

    const lines = [
      `# Relatório de Auditoria de Segurança — Pulse`,
      ``,
      `- **Rota testada:** \`${r.method} ${r.target_url}\``,
      `- **Data da análise:** ${formatTime(r.timestamp)}`,
      `- **Nota de segurança:** **${r.score}/100 (${r.grade_label})**`,
      `- **Tempo de execução:** ${r.duration_ms} ms`,
      ``,
      `## Resumo por Severidade`,
      ``,
      `| Crítico | Alto | Médio | Baixo | Aprovados | Total |`,
      `| :---: | :---: | :---: | :---: | :---: | :---: |`,
      `| ${r.critical_count} | ${r.high_count} | ${r.medium_count} | ${r.low_count} | ${r.passed_checks} | ${r.total_checks} |`,
      ``,
      `## Pontos de Atenção e Erros Encontrados`,
      ``
    ];

    if (!issues.length) {
      lines.push(`Nenhum problema de segurança foi encontrado nesta auditoria.`, ``);
    } else {
      issues.forEach((f, idx) => {
        const sevLabel = (SEV_META[f.severity]?.label || f.severity).toUpperCase();
        lines.push(
          `### ${idx + 1}. [${sevLabel}] ${f.title}`,
          ``,
          `- **Categoria / Referência:** ${f.category} (${f.owasp_ref})`,
          `- **Rota testada:** \`${r.method} ${r.target_url}\``,
          `- **Erro encontrado:** ${f.title}`,
          `- **O que causou:** ${f.description}`,
          `- **Evidência observada:** \`${f.evidence}\``,
          `- **Sugestão de correção:** ${f.remediation}`,
          ``
        );
      });
    }

    if (passed.length) {
      lines.push(`## Verificações Aprovadas`, ``);
      passed.forEach((f) => {
        lines.push(`- [x] **${f.title}** (${f.owasp_ref}) — \`${f.evidence}\``);
      });
      lines.push(``);
    }

    return lines.join("\n");
  }

  function buildSecurityHtmlReport(r) {
    const rows = r.findings
      .map(
        (f) => `
      <div class="card">
        <strong>[${escapeHtml((SEV_META[f.severity]?.label || f.severity).toUpperCase())}] ${escapeHtml(f.title)}</strong>
        <span style="float:right;font-size:12px;color:#625b53">${escapeHtml(f.owasp_ref)}</span>
        <p>${escapeHtml(f.description)}</p>
        <p><code>${escapeHtml(f.evidence)}</code></p>
        ${f.severity !== "ok" ? `<p><strong>Como corrigir:</strong> ${escapeHtml(f.remediation)}</p>` : ""}
      </div>`
      )
      .join("");

    return `<!DOCTYPE html>
<html lang="pt-BR">
<head><meta charset="UTF-8"><title>Auditoria de Segurança Pulse — ${escapeHtml(r.target_url)}</title>
<style>
  body{font-family:system-ui,sans-serif;background:#f7f4ef;color:#221f1c;padding:32px;max-width:920px;margin:auto}
  .card{background:#fff;border:1px solid #e5ddd1;border-radius:12px;padding:16px 20px;margin-bottom:12px}
  code{background:#f4f0e8;padding:2px 6px;border-radius:5px}
</style></head>
<body>
  <div class="card">
    <h1>Pulse — Relatório de Segurança (OWASP API)</h1>
    <p><strong>${escapeHtml(r.method)}</strong> <code>${escapeHtml(r.target_url)}</code></p>
    <p>Nota: <strong>${r.score}/100 (${escapeHtml(r.grade_label)})</strong> · Data: ${escapeHtml(formatTime(r.timestamp))}</p>
    <p>Crítico: ${r.critical_count} · Alto: ${r.high_count} · Médio: ${r.medium_count} · Baixo: ${r.low_count} · Aprovados: ${r.passed_checks}</p>
  </div>
  ${rows}
</body></html>`;
  }

  async function executeSecurityAudit() {
    if (!invoke) {
      showToast("Inicie o Pulse via Tauri para executar a auditoria de segurança.");
      return;
    }

    const selectedTargets = secTargets.filter((t) => t.selected);
    const sourceId = $("#sec-source-select").value;
    const baseReq =
      workspace.requests.find((r) => r.id === sourceId) ||
      (currentRequest ? structuredClone(currentRequest) : createBlankRequest());

    const bearerInput = $("#sec-bearer").value.trim();
    if (bearerInput) {
      baseReq.auth = { type: "bearer", token: bearerInput };
    }

    const baseAuditConfig = {
      name: "Auditoria de Segurança",
      request: baseReq,
      check_headers: $("#sec-chk-headers").checked,
      check_cors: $("#sec-chk-cors").checked,
      check_auth: $("#sec-chk-auth").checked,
      check_errors_leaks: $("#sec-chk-leaks").checked,
      check_rate_limit: $("#sec-chk-rate").checked,
      check_surface: $("#sec-chk-surface").checked,
      secondary_bearer_token: $("#sec-bearer-b").value.trim() || null
    };

    const btn = $("#btn-run-security");
    btn.disabled = true;

    // Caso o usuário tenha selecionado 2+ endpoints na lista múltipla, roda todos em paralelo!
    if (selectedTargets.length > 1) {
      btn.textContent = `Auditando ${selectedTargets.length} endpoints em paralelo...`;
      try {
        const batch = await invoke("run_multi_security_audit", {
          targets: selectedTargets.map((t) => ({
            name: t.name,
            method: t.method,
            url: t.url,
            body_type: t.body_type || "none",
            body: t.body || ""
          })),
          sourceLabel: "Seleção Múltipla",
          baseLabel: `${selectedTargets.length} endpoints selecionados`,
          config: baseAuditConfig,
          environment: getActiveEnvironment()
        });
        renderBatchSecuritySummary(batch);
        addHistoryEntry({
          kind: "security",
          title: `Auditoria Múltipla (${batch.total_endpoints} rotas · ${batch.average_score}/100)`,
          badge: batch.grade_label,
          target_url: batch.reports.map((r) => `${r.method} ${r.name.replace(/^[A-Z]+\s+/, "")}`).join(", "),
          status_summary: `${batch.critical_total} crítico · ${batch.high_total} alto · ${batch.medium_total} médio`,
          ok: batch.critical_total === 0 && batch.high_total === 0,
          duration_ms: batch.duration_ms,
          details_json: JSON.stringify({ _batch: true, ...batch })
        });
        showToast(`Auditoria múltipla concluída: ${batch.total_endpoints} endpoints, média ${batch.average_score}/100.`);
      } catch (err) {
        showToast(`Erro na auditoria múltipla: ${err}`);
      } finally {
        btn.disabled = false;
        renderSecurityTargetsList();
      }
      return;
    }

    // Endpoint único (ou 1 selecionado na lista)
    const singleTarget = selectedTargets.length === 1 ? selectedTargets[0] : null;
    const url = singleTarget ? singleTarget.url : $("#sec-url").value.trim();
    const method = singleTarget ? singleTarget.method : $("#sec-method").value;
    if (!url) {
      btn.disabled = false;
      renderSecurityTargetsList();
      showToast("Informe o endpoint alvo ou carregue endpoints para auditar.");
      return;
    }

    const reqForAudit = {
      ...structuredClone(baseReq),
      method,
      url
    };
    if (singleTarget && singleTarget.body) {
      reqForAudit.body_type = singleTarget.body_type || "json";
      reqForAudit.body = singleTarget.body;
    }

    const config = {
      ...baseAuditConfig,
      name: `Auditoria — ${method} ${url}`,
      request: reqForAudit
    };

    btn.textContent = "Auditando segurança...";
    try {
      const report = await invoke("run_security_audit", {
        config,
        environment: getActiveEnvironment()
      });
      renderSecurityReport(report);

      addHistoryEntry({
        kind: "security",
        title: `Auditoria de Segurança (${report.score}/100)`,
        badge: report.grade_label,
        target_url: report.target_url,
        status_summary: `${report.critical_count} crítico · ${report.high_count} alto · ${report.medium_count} médio`,
        ok: report.critical_count === 0 && report.high_count === 0,
        duration_ms: report.duration_ms,
        details_json: JSON.stringify(report)
      });
      showToast(`Auditoria concluída: nota ${report.score}/100 (${report.grade_label}).`);
    } catch (err) {
      showToast(`Erro na auditoria: ${err}`);
    } finally {
      btn.disabled = false;
      renderSecurityTargetsList();
    }
  }

  async function executeBatchSecurityAudit() {
    if (!invoke) {
      showToast("Inicie o Pulse via Tauri para executar a auditoria em lote.");
      return;
    }
    const baseInput = ($("#sec-discovery-base").value || $("#sec-url").value || "{{base_url}}").trim();
    const baseReq = currentRequest ? structuredClone(currentRequest) : createBlankRequest();
    const bearerInput = $("#sec-bearer").value.trim();
    if (bearerInput) baseReq.auth = { type: "bearer", token: bearerInput };

    const config = {
      name: "Auditoria em Lote",
      request: baseReq,
      check_headers: $("#sec-chk-headers").checked,
      check_cors: $("#sec-chk-cors").checked,
      check_auth: $("#sec-chk-auth").checked,
      check_errors_leaks: $("#sec-chk-leaks").checked,
      check_rate_limit: $("#sec-chk-rate").checked,
      check_surface: $("#sec-chk-surface").checked,
      secondary_bearer_token: $("#sec-bearer-b").value.trim() || null
    };

    const btn = $("#btn-run-batch-security");
    btn.disabled = true;
    btn.textContent = "Auditando todos os endpoints...";

    try {
      const batch = await invoke("run_batch_security_audit", {
        baseUrl: baseInput,
        config,
        environment: getActiveEnvironment()
      });
      renderBatchSecuritySummary(batch);

      addHistoryEntry({
        kind: "security",
        title: `Auditoria em Lote (${batch.total_endpoints} rotas · ${batch.average_score}/100)`,
        badge: batch.grade_label,
        target_url: batch.base_url,
        status_summary: `${batch.critical_total} crítico · ${batch.high_total} alto · ${batch.medium_total} médio`,
        ok: batch.critical_total === 0 && batch.high_total === 0,
        duration_ms: batch.duration_ms,
        details_json: JSON.stringify({ _batch: true, ...batch })
      });
      showToast(`Auditoria em lote concluída: ${batch.total_endpoints} endpoints, média ${batch.average_score}/100.`);
    } catch (err) {
      showToast(`Erro na auditoria em lote: ${err}`);
    } finally {
      btn.disabled = false;
      btn.textContent = "Auditar Todos os Endpoints da Base URL (Lote)";
    }
  }

  /* ==================== HEALTH MONITOR ==================== */
  function renderHealthTargets() {
    const grid = $("#health-grid");
    if (!workspace.health_targets.length) {
      grid.innerHTML = `<div class="card empty-state"><h3>Nenhuma aplicação cadastrada</h3><p>Clique em <strong>+ Adicionar Aplicação</strong> para começar a monitorar seus serviços.</p></div>`;
      return;
    }

    grid.innerHTML = workspace.health_targets
      .map((t) => {
        const res = healthResultsMap[t.id];
        const badgeCls = !res
          ? "neutral"
          : res.status_label === "Saudável"
          ? "ok"
          : res.status_label === "Lento"
          ? "warn"
          : "err";

        return `
        <div class="card health-card">
          <div class="health-card-top">
            <div>
              <h3>${escapeHtml(t.name)}</h3>
              <div class="health-url">${escapeHtml(t.url)}</div>
            </div>
            <span class="badge ${badgeCls}">${res ? escapeHtml(res.status_label) : "Não verificado"}</span>
          </div>
          <div class="health-metrics">
            <span class="badge neutral">Esperado: HTTP ${t.expected_status}</span>
            <span class="badge neutral">Meta: ≤ ${t.max_latency_ms} ms</span>
            ${res ? `<span class="badge ${res.is_https ? "ok" : "warn"}">${res.is_https ? "HTTPS" : "HTTP"}</span>` : ""}
            ${res && res.status_code ? `<span class="badge neutral">Atual: ${res.status_code} · ${res.latency_ms} ms</span>` : ""}
          </div>
          <div class="health-hint">
            ${res ? escapeHtml(res.friendly_hint) : "Clique em \"Verificar Todas Agora\" para testar disponibilidade e latência."}
          </div>
          <div style="display:flex;justify-content:space-between;align-items:center;margin-top:4px;">
            <span class="muted-text" style="font-size:11.5px;">${res ? `Checado às ${formatTime(res.checked_at)}` : t.keyword ? `Palavra-chave: "${escapeHtml(t.keyword)}"` : "Sem palavra-chave"}</span>
            <button class="btn-ghost danger" data-del-health="${escapeHtml(t.id)}" style="padding:4px 8px;font-size:12px;">Remover</button>
          </div>
        </div>`;
      })
      .join("");

    grid.querySelectorAll("[data-del-health]").forEach((btn) => {
      btn.addEventListener("click", () => {
        workspace.health_targets = workspace.health_targets.filter((h) => h.id !== btn.dataset.delHealth);
        persistWorkspace();
        renderHealthTargets();
      });
    });
  }

  async function runAllHealthChecks() {
    if (!invoke) {
      showToast("Inicie via Tauri para executar verificações de saúde nativas.");
      return;
    }
    if (!workspace.health_targets.length) {
      showToast("Adicione ao menos uma aplicação para verificar.");
      return;
    }

    const btn = $("#btn-run-health");
    btn.disabled = true;
    btn.textContent = "Verificando...";

    try {
      const results = await invoke("run_health_checks", {
        targets: workspace.health_targets,
        environment: getActiveEnvironment()
      });
      results.forEach((r) => {
        healthResultsMap[r.target_id] = r;
      });
      renderHealthTargets();

      const healthyCount = results.filter((r) => r.healthy).length;
      addHistoryEntry({
        kind: "health",
        title: `Verificação de saúde (${results.length} apps)`,
        badge: `${healthyCount}/${results.length} OK`,
        target_url: results.map((r) => r.name).join(", "),
        status_summary: `${healthyCount} saudável(is) de ${results.length} verificada(s)`,
        ok: healthyCount === results.length,
        duration_ms: Math.max(0, ...results.map((r) => r.latency_ms)),
        details_json: JSON.stringify(results)
      });

      showToast(`Verificação concluída: ${healthyCount} de ${results.length} saudáveis.`);
    } catch (err) {
      showToast(`Erro ao verificar saúde: ${err}`);
    } finally {
      btn.disabled = false;
      btn.textContent = "Verificar Todas Agora";
    }
  }

  /* ==================== ENVIRONMENTS ==================== */
  function renderEnvironmentsView() {
    const listWrap = $("#env-list");
    listWrap.innerHTML = workspace.environments
      .map((env) => {
        const hasTls = Boolean(env.tls && env.tls.enabled && (env.tls.pfx_base64?.trim() || env.tls.cert_pem?.trim() || env.tls.ca_pem?.trim()));
        return `
      <button class="env-item ${env.id === selectedEnvId ? "active" : ""}" data-env-id="${escapeHtml(env.id)}">
        <span>${escapeHtml(env.name)}</span>
        <div style="display:flex;align-items:center;gap:5px;">
          ${hasTls ? `<span class="badge ok" style="font-size:10px;padding:1px 6px;">mTLS</span>` : ""}
          <span class="tab-pill">${env.variables.length}</span>
        </div>
      </button>`;
      })
      .join("");

    listWrap.querySelectorAll(".env-item").forEach((btn) => {
      btn.addEventListener("click", () => {
        selectedEnvId = btn.dataset.envId;
        renderEnvironmentsView();
      });
    });

    const activeEdit = workspace.environments.find((e) => e.id === selectedEnvId);
    const varsWrap = $("#env-vars-table");

    if (!activeEdit) {
      $("#env-name-input").value = "";
      varsWrap.innerHTML = `<p class="muted-text">Selecione ou crie um ambiente.</p>`;
      renderEnvTlsSection(null);
      return;
    }

    $("#env-name-input").value = activeEdit.name;
    renderEnvTlsSection(activeEdit);
    if (!activeEdit.variables.length) {
      varsWrap.innerHTML = `<p class="muted-text">Nenhuma variável neste ambiente. Clique em "+ Variável".</p>`;
      return;
    }

    varsWrap.innerHTML = activeEdit.variables
      .map(
        (v, idx) => `
      <div class="kv-row" data-idx="${idx}">
        <input type="checkbox" class="ev-en" ${v.enabled ? "checked" : ""} />
        <input type="text" class="ev-key" placeholder="ex: base_url" value="${escapeHtml(v.key)}" />
        <input type="${v.is_secret ? "password" : "text"}" class="ev-val" placeholder="Valor" value="${escapeHtml(v.value)}" />
        <label class="secret-toggle"><input type="checkbox" class="ev-sec" ${v.is_secret ? "checked" : ""} /> Secreta</label>
        <button type="button" class="row-del">×</button>
      </div>`
      )
      .join("");

    varsWrap.querySelectorAll(".kv-row").forEach((row) => {
      const idx = Number(row.dataset.idx);
      row.querySelector(".ev-en").addEventListener("change", (e) => {
        activeEdit.variables[idx].enabled = e.target.checked;
        persistWorkspace();
        refreshAllVariableHighlights();
      });
      row.querySelector(".ev-key").addEventListener("input", (e) => {
        activeEdit.variables[idx].key = e.target.value;
        persistWorkspace();
        refreshAllVariableHighlights();
      });
      row.querySelector(".ev-val").addEventListener("input", (e) => {
        activeEdit.variables[idx].value = e.target.value;
        persistWorkspace();
        refreshAllVariableHighlights();
      });
      row.querySelector(".ev-sec").addEventListener("change", (e) => {
        activeEdit.variables[idx].is_secret = e.target.checked;
        persistWorkspace();
        renderEnvironmentsView();
        refreshAllVariableHighlights();
      });
      row.querySelector(".row-del").addEventListener("click", () => {
        activeEdit.variables.splice(idx, 1);
        persistWorkspace();
        renderEnvironmentsView();
        refreshAllVariableHighlights();
      });
    });
  }

  function renderEnvTlsSection(env) {
    const tlsSection = $(".tls-section");
    if (!tlsSection) return;
    if (!env) {
      tlsSection.classList.add("hidden");
      return;
    }
    tlsSection.classList.remove("hidden");
    const tls = ensureEnvTls(env);

    $("#env-tls-enabled").checked = Boolean(tls.enabled);
    $("#env-tls-insecure").checked = Boolean(tls.accept_invalid_certs);
    $("#env-tls-body").classList.toggle("disabled-dim", !tls.enabled);

    const hasPfx = Boolean(tls.pfx_base64 && tls.pfx_base64.trim());
    const hasCert = Boolean(tls.cert_pem && tls.cert_pem.trim());
    const hasKey = Boolean(tls.key_pem && tls.key_pem.trim());
    const hasCa = Boolean(tls.ca_pem && tls.ca_pem.trim());

    const statusBadge = $("#env-tls-status-badge");
    if (!tls.enabled) {
      statusBadge.textContent = "Inativo";
      statusBadge.className = "badge neutral";
    } else if (hasPfx) {
      statusBadge.textContent = "mTLS (.pfx) Pronto";
      statusBadge.className = "badge ok";
    } else if (hasCert && (hasKey || tls.cert_pem.includes("PRIVATE KEY-----"))) {
      statusBadge.textContent = "mTLS Pronto";
      statusBadge.className = "badge ok";
    } else if (hasCert && !hasKey) {
      statusBadge.textContent = "Falta chave privada";
      statusBadge.className = "badge warn";
    } else if (hasCa || tls.accept_invalid_certs) {
      statusBadge.textContent = "TLS Customizado";
      statusBadge.className = "badge ok";
    } else {
      statusBadge.textContent = "Ativo (sem arquivos)";
      statusBadge.className = "badge warn";
    }

    const pfxBadge = $("#tls-pfx-badge");
    if (pfxBadge) {
      pfxBadge.textContent = hasPfx ? `${tls.pfx_filename || "certificado.pfx"} (DPAPI)` : "Opcional";
      pfxBadge.className = `badge ${hasPfx ? "ok" : "neutral"}`;
    }
    const pfxClear = $("#btn-tls-pfx-clear");
    if (pfxClear) pfxClear.classList.toggle("hidden", !hasPfx);
    const pfxPass = $("#tls-pfx-password");
    if (pfxPass && document.activeElement !== pfxPass) {
      pfxPass.value = tls.pfx_password || "";
    }

    const certBadge = $("#tls-cert-badge");
    certBadge.textContent = hasCert ? tls.cert_filename || "Certificado PEM colado" : "Não carregado";
    certBadge.className = `badge ${hasCert ? "ok" : "neutral"}`;
    $("#btn-tls-cert-clear").classList.toggle("hidden", !hasCert);
    $("#tls-cert-pem").value = tls.cert_pem || "";

    const keyBadge = $("#tls-key-badge");
    keyBadge.textContent = hasKey ? `${tls.key_filename || "Chave PEM"} (protegida)` : "Não carregada";
    keyBadge.className = `badge ${hasKey ? "ok" : "neutral"}`;
    $("#btn-tls-key-clear").classList.toggle("hidden", !hasKey);
    $("#tls-key-pem").value = tls.key_pem || "";

    const caBadge = $("#tls-ca-badge");
    caBadge.textContent = hasCa ? tls.ca_filename || "CA PEM colado" : "Opcional";
    caBadge.className = `badge ${hasCa ? "ok" : "neutral"}`;
    $("#btn-tls-ca-clear").classList.toggle("hidden", !hasCa);
    $("#tls-ca-pem").value = tls.ca_pem || "";
  }

  /* ==================== HISTORY, REOPEN & STRESS COMPARE ==================== */
  function renderStressComparison() {
    const card = $("#stress-compare-card");
    if (selectedCompareIds.length !== 2) {
      card.classList.add("hidden");
      return;
    }
    const entries = selectedCompareIds
      .map((id) => workspace.history.find((h) => h.id === id))
      .filter(Boolean);
    if (entries.length !== 2) {
      card.classList.add("hidden");
      return;
    }

    let a, b;
    try {
      // Ordena mais antigo como Baseline (A) e mais recente como Atual (B)
      const sorted = [...entries].sort((x, y) => new Date(x.timestamp) - new Date(y.timestamp));
      a = JSON.parse(sorted[0].details_json);
      b = JSON.parse(sorted[1].details_json);
      $("#stress-compare-sub").textContent = `Baseline: "${sorted[0].title}" (${formatTime(sorted[0].timestamp)})  vs  Atual: "${sorted[1].title}" (${formatTime(sorted[1].timestamp)})`;
    } catch {
      showToast("Não foi possível comparar estes registros.");
      return;
    }

    const fmtDelta = (baseVal, curVal, higherIsBetter = false, unit = "") => {
      if (!baseVal) {
        const diff = curVal - baseVal;
        if (Math.abs(diff) < 0.01) return { text: "Igual", cls: "neutral" };
        const better = higherIsBetter ? diff > 0 : diff < 0;
        return { text: `${diff > 0 ? "+" : ""}${diff.toFixed(1)}${unit}`, cls: better ? "ok" : "err" };
      }
      const pct = ((curVal - baseVal) / baseVal) * 100;
      if (Math.abs(pct) < 1) return { text: "≈ 0%", cls: "neutral" };
      const better = higherIsBetter ? pct > 0 : pct < 0;
      return { text: `${pct > 0 ? "+" : ""}${pct.toFixed(1)}%`, cls: better ? "ok" : "err" };
    };

    const metrics = [
      { label: "Vazão (RPS)", a: `${a.rps}/s`, b: `${b.rps}/s`, d: fmtDelta(a.rps, b.rps, true, "/s") },
      { label: "Latência Média", a: `${a.avg_ms} ms`, b: `${b.avg_ms} ms`, d: fmtDelta(a.avg_ms, b.avg_ms, false, " ms") },
      { label: "Mediana (p50)", a: `${a.p50_ms} ms`, b: `${b.p50_ms} ms`, d: fmtDelta(a.p50_ms, b.p50_ms, false, " ms") },
      { label: "Latência p95", a: `${a.p95_ms} ms`, b: `${b.p95_ms} ms`, d: fmtDelta(a.p95_ms, b.p95_ms, false, " ms") },
      { label: "Latência p99", a: `${a.p99_ms} ms`, b: `${b.p99_ms} ms`, d: fmtDelta(a.p99_ms, b.p99_ms, false, " ms") },
      { label: "Taxa de Erro", a: `${a.error_rate_pct}%`, b: `${b.error_rate_pct}%`, d: fmtDelta(a.error_rate_pct, b.error_rate_pct, false, "%") }
    ];

    $("#stress-compare-body").innerHTML = metrics
      .map(
        (m) => `
      <div class="compare-cell">
        <span class="compare-cell-label">${m.label}</span>
        <div class="compare-cell-vals">${m.a} → <strong>${m.b}</strong></div>
        <span class="badge ${m.d.cls}" style="align-self:flex-start;">${m.d.text}</span>
      </div>`
      )
      .join("");
    card.classList.remove("hidden");
  }

  function reopenHistoryEntry(entry) {
    if (!entry || !entry.details_json) return;
    let data;
    try {
      data = JSON.parse(entry.details_json);
    } catch {
      return;
    }

    if (entry.kind === "load") {
      lastStressSummary = data;
      updateStressKpis(data);
      renderStressChart(data.timeline || []);
      renderStatusDistribution(data.status_counts, data.error_samples, data.threshold_notes);
      $("#btn-export-stress-pdf").classList.remove("hidden");
      $("#btn-export-stress-json").classList.remove("hidden");
      $("#btn-export-stress-html").classList.remove("hidden");
      switchView("stress");
      showToast(`Relatório "${entry.title}" reaberto.`);
    } else if (entry.kind === "security") {
      if (data._batch) {
        renderBatchSecuritySummary(data);
      } else {
        renderSecurityReport(data);
      }
      switchView("security");
      showToast("Auditoria de segurança reaberta.");
    } else if (entry.kind === "api" && data.resolved_url) {
      renderApiResponse(data);
      switchView("api");
      showToast("Resposta da API reaberta.");
    }
  }

  function renderHistory() {
    $("#history-count-badge").textContent = workspace.history.length;
    const compareBtn = $("#btn-compare-stress");
    if (compareBtn) {
      compareBtn.classList.toggle("hidden", selectedCompareIds.length !== 2);
    }

    const listWrap = $("#history-list");
    const filtered = workspace.history.filter((h) => historyFilter === "all" || h.kind === historyFilter);

    if (!filtered.length) {
      listWrap.innerHTML = `
        <div class="card empty-state">
          <div class="empty-icon">◔</div>
          <h3>Nenhum registro ainda</h3>
          <p>Execute testes de API, estresse, segurança ou monitoramento de saúde para acompanhar a linha do tempo aqui.</p>
        </div>`;
      return;
    }

    listWrap.innerHTML = filtered
      .map(
        (h) => `
      <div class="card history-card">
        <div class="history-left">
          <span class="badge ${h.ok ? "ok" : "err"}">${escapeHtml(h.badge)}</span>
          <div class="history-meta">
            <div class="history-title">${escapeHtml(h.title)}</div>
            <div class="history-url">${escapeHtml(h.target_url)}</div>
          </div>
        </div>
        <div class="history-right">
          ${
            h.kind === "load"
              ? `<label class="compare-check"><input type="checkbox" class="hist-compare-chk" data-hist-id="${escapeHtml(h.id)}" ${selectedCompareIds.includes(h.id) ? "checked" : ""} /> Comparar</label>`
              : ""
          }
          <span class="badge neutral">${escapeHtml(h.status_summary)}</span>
          ${
            ["api", "load", "security"].includes(h.kind)
              ? `<button type="button" class="btn-soft sm hist-reopen-btn" data-hist-id="${escapeHtml(h.id)}">Abrir</button>`
              : ""
          }
          <span class="muted-text" style="font-size:12px;">${formatTime(h.timestamp)}</span>
        </div>
      </div>`
      )
      .join("");

    listWrap.querySelectorAll(".hist-reopen-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        const entry = workspace.history.find((h) => h.id === btn.dataset.histId);
        if (entry) reopenHistoryEntry(entry);
      });
    });

    listWrap.querySelectorAll(".hist-compare-chk").forEach((chk) => {
      chk.addEventListener("change", () => {
        const id = chk.dataset.histId;
        if (chk.checked) {
          if (!selectedCompareIds.includes(id)) {
            if (selectedCompareIds.length >= 2) selectedCompareIds.shift();
            selectedCompareIds.push(id);
          }
        } else {
          selectedCompareIds = selectedCompareIds.filter((x) => x !== id);
        }
        renderHistory();
        if (selectedCompareIds.length === 2) renderStressComparison();
        else $("#stress-compare-card").classList.add("hidden");
      });
    });
  }

  function renderAll() {
    renderTopEnvSelect();
    renderCollections();
    renderApiForm();
    renderHealthTargets();
    renderEnvironmentsView();
    renderHistory();

    const exportDirInput = $("#setting-export-dir");
    if (exportDirInput) {
      exportDirInput.value = workspace.export_dir || "";
    }

    // Seed stress and security URL with first request if empty
    if (!$("#stress-url").value && currentRequest) {
      $("#stress-url").value = currentRequest.url;
      $("#stress-method").value = currentRequest.method;
    }
    if (!$("#sec-url").value && currentRequest) {
      $("#sec-url").value = currentRequest.url;
      $("#sec-method").value = currentRequest.method;
    }
    refreshAllVariableHighlights();
  }

  /* ==================== EVENT WIRING ==================== */
  function wireEvents() {
    $$(".nav-item").forEach((btn) => {
      btn.addEventListener("click", () => switchView(btn.dataset.view));
    });

    $("#active-env-select").addEventListener("change", (e) => {
      workspace.active_environment_id = e.target.value || null;
      persistWorkspace();
      renderTopEnvSelect();
      refreshAllVariableHighlights();
      showToast(
        workspace.active_environment_id
          ? `Ambiente ativo: ${getActiveEnvironment()?.name}`
          : "Executando sem variáveis de ambiente."
      );
    });

    // Enhance primary variable-aware inputs & tooltip behavior
    enhanceVariableInput($("#req-url"), { mono: true });
    enhanceVariableInput($("#stress-url"), { mono: true });
    enhanceVariableInput($("#ht-url"), { mono: true });
    enhanceVariableInput($("#api-discovery-base"), { mono: true });
    enhanceVariableInput($("#stress-discovery-base"), { mono: true });
    enhanceVariableInput($("#sec-url"), { mono: true });
    enhanceVariableInput($("#sec-bearer"), { mono: true });
    enhanceVariableInput($("#sec-bearer-b"), { mono: true });
    enhanceVariableInput($("#sec-discovery-base"), { mono: true });
    enhanceVariableInput($("#ws-url"), { mono: true });
    attachVariableHover($("#req-body"), $("#req-body-highlight"));

    // GraphQL Introspection
    $("#btn-gql-introspect").addEventListener("click", async () => {
      syncRequestInputsToState();
      if (!invoke) return;
      const introspectReq = {
        ...structuredClone(currentRequest),
        method: "POST",
        body_type: "json",
        body: JSON.stringify({
          query: "query IntrospectionQuery { __schema { queryType { name fields { name description } } mutationType { name fields { name description } } } }"
        })
      };
      showToast("Consultando schema GraphQL (__schema)...");
      const res = await invoke("execute_api_request", {
        request: introspectReq,
        environment: getActiveEnvironment()
      });
      renderApiResponse(res);
    });

    // Data-Driven Testing (CSV / JSON)
    const parseDataDrivenRows = (rawText) => {
      const txt = String(rawText || "").trim();
      if (!txt) return [];
      if (txt.startsWith("[")) {
        try {
          const arr = JSON.parse(txt);
          return Array.isArray(arr) ? arr.filter((x) => x && typeof x === "object") : [];
        } catch {
          return [];
        }
      }
      const lines = txt.split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
      if (lines.length < 2) return [];
      const sep = lines[0].includes(";") && !lines[0].includes(",") ? ";" : ",";
      const headers = lines[0].split(sep).map((h) => h.trim().replace(/^"|"$/g, ""));
      return lines.slice(1).map((line) => {
        const vals = line.split(sep).map((v) => v.trim().replace(/^"|"$/g, ""));
        const row = {};
        headers.forEach((h, i) => {
          if (h) row[h] = vals[i] ?? "";
        });
        return row;
      });
    };

    const updateDataDrivenPreview = () => {
      const rows = parseDataDrivenRows($("#dd-raw-input").value);
      const cols = rows.length ? Object.keys(rows[0]).join(", ") : "";
      $("#dd-preview-badge").textContent = rows.length
        ? `${rows.length} linha(s) · colunas: ${cols}`
        : "0 linha(s)";
    };

    const closeDdModal = () => $("#datadriven-modal").classList.add("hidden");
    $("#btn-open-datadriven").addEventListener("click", () => {
      $("#dd-results-list").classList.add("hidden");
      $("#dd-results-list").innerHTML = "";
      updateDataDrivenPreview();
      $("#datadriven-modal").classList.remove("hidden");
    });
    $("#btn-close-dd-modal").addEventListener("click", closeDdModal);
    $("#btn-cancel-dd-modal").addEventListener("click", closeDdModal);
    $("#datadriven-modal").addEventListener("click", (e) => {
      if (e.target === $("#datadriven-modal")) closeDdModal();
    });
    $("#dd-raw-input").addEventListener("input", updateDataDrivenPreview);
    $("#btn-dd-load-file").addEventListener("click", () => $("#dd-file-input").click());
    $("#dd-file-input").addEventListener("change", (e) => {
      const file = e.target.files?.[0];
      if (!file) return;
      const reader = new FileReader();
      reader.onload = () => {
        $("#dd-raw-input").value = String(reader.result || "");
        updateDataDrivenPreview();
        showToast(`Massa "${file.name}" carregada.`);
      };
      reader.readAsText(file);
      e.target.value = "";
    });

    $("#btn-run-datadriven").addEventListener("click", async () => {
      if (!invoke) return;
      syncRequestInputsToState();
      const rows = parseDataDrivenRows($("#dd-raw-input").value);
      if (!rows.length) {
        showToast("Informe ao menos 1 linha válida em CSV ou JSON array.");
        return;
      }
      const listEl = $("#dd-results-list");
      listEl.classList.remove("hidden");
      listEl.innerHTML = "";
      const btn = $("#btn-run-datadriven");
      btn.disabled = true;
      btn.textContent = `Executando ${rows.length} iterações...`;

      let passed = 0;
      let failed = 0;
      const baseEnv = getActiveEnvironment();
      const preparedReq = prepareRequestForBackend(currentRequest);

      for (let i = 0; i < rows.length; i++) {
        const row = rows[i];
        const mergedEnv = baseEnv
          ? structuredClone(baseEnv)
          : { id: "dd", name: "DataDriven", variables: [], tls: { enabled: false, cert_filename: "", cert_pem: "", key_filename: "", key_pem: "", pfx_filename: "", pfx_base64: "", pfx_password: "", ca_filename: "", ca_pem: "", accept_invalid_certs: false } };
        Object.entries(row).forEach(([k, v]) => {
          const existing = mergedEnv.variables.find((x) => x.key === k);
          if (existing) {
            existing.value = String(v);
            existing.enabled = true;
          } else {
            mergedEnv.variables.push({ key: k, value: String(v), is_secret: false, enabled: true });
          }
        });

        const res = await invoke("execute_api_request", { request: preparedReq, environment: mergedEnv });
        const ok = !res.error && res.status >= 200 && res.status < 400 && res.all_assertions_passed;
        if (ok) passed++;
        else failed++;

        const el = document.createElement("div");
        el.className = `runner-item ${ok ? "ok" : "fail"}`;
        el.innerHTML = `
          <div style="min-width:0;">
            <strong>Linha #${i + 1}</strong> <span class="mono" style="font-size:11.5px;color:var(--ink-secondary);">${escapeHtml(JSON.stringify(row).slice(0, 90))}</span>
            <div class="muted-text" style="font-size:11.5px;">${escapeHtml(res.error || `${res.status_text} · ${res.duration_ms} ms`)}</div>
          </div>
          <span class="badge ${ok ? "ok" : "err"}">${ok ? "Passou" : "Falhou"}</span>`;
        listEl.appendChild(el);
      }

      btn.disabled = false;
      btn.textContent = "Executar Massa de Dados";
      showToast(`Massa concluída: ${passed} aprovada(s), ${failed} falha(s).`);
    });

    // WebSocket Client
    const renderWsLog = () => {
      const wrap = $("#ws-log");
      $("#ws-msg-count").textContent = `${wsMessages.length} mensagem(ns) registrada(s)`;
      if (!wsMessages.length) {
        wrap.innerHTML = `<div class="empty-state compact"><p>Conecte-se a um servidor WebSocket para enviar e receber mensagens ao vivo.</p></div>`;
        return;
      }
      wrap.innerHTML = wsMessages
        .map(
          (m) => `
        <div class="ws-msg ${m.dir}">
          <div class="ws-msg-head">
            <strong>${m.dir === "sent" ? "↑ Enviada" : m.dir === "recv" ? "↓ Recebida" : "• Sistema"}</strong>
            <span class="mono">${m.time}</span>
          </div>
          <div class="ws-msg-body">${escapeHtml(m.text)}</div>
        </div>`
        )
        .join("");
      wrap.scrollTop = wrap.scrollHeight;
    };

    const pushWsMsg = (dir, text) => {
      const now = new Date().toLocaleTimeString("pt-BR");
      wsMessages.push({ dir, text, time: now });
      if (wsMessages.length > 200) wsMessages.shift();
      renderWsLog();
    };

    const setWsUiConnected = (connected) => {
      $("#btn-ws-connect").classList.toggle("hidden", connected);
      $("#btn-ws-disconnect").classList.toggle("hidden", !connected);
      $("#btn-ws-send").disabled = !connected;
      $("#ws-connected-pill").classList.toggle("hidden", !connected);
      const badge = $("#ws-status-badge");
      badge.textContent = connected ? "Conectado" : "Desconectado";
      badge.className = `badge ${connected ? "ok" : "neutral"}`;
    };

    $("#btn-ws-connect").addEventListener("click", () => {
      let rawUrl = $("#ws-url").value.trim();
      const env = getActiveEnvironment();
      if (env) {
        env.variables.forEach((v) => {
          if (v.enabled && v.key.trim()) {
            rawUrl = rawUrl.replaceAll(`{{${v.key.trim()}}}`, v.value);
          }
        });
      }
      if (!rawUrl || (!rawUrl.startsWith("ws://") && !rawUrl.startsWith("wss://"))) {
        showToast("Informe uma URL WebSocket começando com ws:// ou wss://");
        return;
      }
      if (activeWs) {
        try { activeWs.close(); } catch {}
      }
      try {
        activeWs = new WebSocket(rawUrl);
        pushWsMsg("sys", `Conectando em ${rawUrl}...`);
        activeWs.onopen = () => {
          setWsUiConnected(true);
          pushWsMsg("sys", "Conexão WebSocket estabelecida.");
          showToast("WebSocket conectado!");
        };
        activeWs.onmessage = (ev) => {
          pushWsMsg("recv", typeof ev.data === "string" ? ev.data : "[dados binários]");
        };
        activeWs.onerror = () => {
          pushWsMsg("sys", "Erro na conexão WebSocket.");
        };
        activeWs.onclose = (ev) => {
          setWsUiConnected(false);
          pushWsMsg("sys", `Conexão encerrada (código ${ev.code}).`);
          activeWs = null;
        };
      } catch (err) {
        showToast(`Falha ao abrir WebSocket: ${err}`);
      }
    });

    $("#btn-ws-disconnect").addEventListener("click", () => {
      if (activeWs) activeWs.close();
    });

    const sendWsCurrent = () => {
      if (!activeWs || activeWs.readyState !== WebSocket.OPEN) return;
      const msg = $("#ws-message-input").value;
      if (!msg.trim()) return;
      activeWs.send(msg);
      pushWsMsg("sent", msg);
    };

    $("#btn-ws-send").addEventListener("click", sendWsCurrent);
    $("#ws-message-input").addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
        e.preventDefault();
        sendWsCurrent();
      }
    });
    $("#btn-ws-format").addEventListener("click", () => {
      try {
        $("#ws-message-input").value = JSON.stringify(JSON.parse($("#ws-message-input").value), null, 2);
      } catch {
        showToast("Mensagem não é um JSON válido.");
      }
    });
    $("#btn-ws-clear").addEventListener("click", () => {
      wsMessages = [];
      renderWsLog();
    });

    // Native PFX / P12 certificate slot wiring
    $("#btn-tls-pfx-upload").addEventListener("click", () => $("#tls-pfx-file").click());
    $("#tls-pfx-file").addEventListener("change", (e) => {
      const file = e.target.files?.[0];
      const env = workspace.environments.find((x) => x.id === selectedEnvId);
      if (!file || !env) return;
      const reader = new FileReader();
      reader.onload = () => {
        const dataUrl = String(reader.result || "");
        const b64 = dataUrl.includes(",") ? dataUrl.split(",")[1] : dataUrl;
        const tls = ensureEnvTls(env);
        tls.pfx_base64 = b64;
        tls.pfx_filename = file.name;
        tls.enabled = true;
        persistWorkspace();
        renderTopEnvSelect();
        renderEnvironmentsView();
        showToast(`Certificado A1 "${file.name}" carregado e protegido via DPAPI!`);
      };
      reader.readAsDataURL(file);
      e.target.value = "";
    });
    $("#tls-pfx-password").addEventListener("input", (e) => {
      const env = workspace.environments.find((x) => x.id === selectedEnvId);
      if (!env) return;
      ensureEnvTls(env).pfx_password = e.target.value;
      persistWorkspace();
    });
    $("#btn-tls-pfx-clear").addEventListener("click", () => {
      const env = workspace.environments.find((x) => x.id === selectedEnvId);
      if (!env) return;
      const tls = ensureEnvTls(env);
      tls.pfx_base64 = "";
      tls.pfx_filename = "";
      tls.pfx_password = "";
      persistWorkspace();
      renderTopEnvSelect();
      renderEnvironmentsView();
      showToast("Certificado .pfx/.p12 removido.");
    });

    // Extract Variable (Chaining)
    $("#btn-extract-var").addEventListener("click", extractVariableFromLastResponse);

    // Import Modal (cURL / Postman / OpenAPI)
    const closeImportModal = () => $("#import-modal").classList.add("hidden");
    $("#btn-open-import").addEventListener("click", () => {
      $("#import-collection-name").value = "";
      $("#import-raw-text").value = "";
      $("#import-modal").classList.remove("hidden");
      setTimeout(() => $("#import-raw-text").focus(), 30);
    });
    $("#btn-close-import-modal").addEventListener("click", closeImportModal);
    $("#btn-cancel-import-modal").addEventListener("click", closeImportModal);
    $("#import-modal").addEventListener("click", (e) => {
      if (e.target === $("#import-modal")) closeImportModal();
    });
    $("#btn-import-file").addEventListener("click", () => $("#import-file-input").click());
    $("#import-file-input").addEventListener("change", (e) => {
      const file = e.target.files?.[0];
      if (!file) return;
      const reader = new FileReader();
      reader.onload = () => {
        $("#import-raw-text").value = String(reader.result || "");
        showToast(`Arquivo "${file.name}" carregado.`);
      };
      reader.readAsText(file);
      e.target.value = "";
    });
    $("#btn-confirm-import").addEventListener("click", async () => {
      if (!invoke) {
        showToast("Inicie via Tauri para importar coleções.");
        return;
      }
      const rawContent = $("#import-raw-text").value;
      const collectionName = $("#import-collection-name").value;
      try {
        const res = await invoke("import_requests", { rawContent, collectionName });
        res.requests.forEach((r) => workspace.requests.push(r));
        currentRequest = structuredClone(res.requests[0]);
        persistWorkspace();
        closeImportModal();
        renderCollections();
        renderApiForm();
        switchView("api");
        showToast(`Importado com sucesso: ${res.source_label}!`);
      } catch (err) {
        showToast(`Erro ao importar: ${err}`);
      }
    });

    // Runner Modal close
    const closeRunnerModal = () => $("#runner-modal").classList.add("hidden");
    $("#btn-close-runner-modal").addEventListener("click", closeRunnerModal);
    $("#btn-done-runner-modal").addEventListener("click", closeRunnerModal);
    $("#runner-modal").addEventListener("click", (e) => {
      if (e.target === $("#runner-modal")) closeRunnerModal();
    });

    // Compare & Workspace Backup
    $("#btn-compare-stress").addEventListener("click", renderStressComparison);
    $("#btn-close-compare").addEventListener("click", () => $("#stress-compare-card").classList.add("hidden"));

    // Export directory settings
    $("#setting-export-dir").addEventListener("change", (e) => {
      workspace.export_dir = e.target.value.trim();
      persistWorkspace();
      showToast("Pasta padrão de exportações atualizada.");
    });
    $("#btn-pick-export-dir").addEventListener("click", async () => {
      if (!invoke) {
        showToast("Disponível apenas no aplicativo desktop.");
        return;
      }
      try {
        const picked = await invoke("pick_export_folder", {
          initialDir: workspace.export_dir || null
        });
        if (picked) {
          workspace.export_dir = picked;
          $("#setting-export-dir").value = picked;
          persistWorkspace();
          showToast(`Pasta de exportações definida: ${picked}`);
        }
      } catch (err) {
        showToast(`Erro ao selecionar pasta: ${err}`);
      }
    });
    $("#btn-open-export-dir").addEventListener("click", async () => {
      if (!invoke) return;
      const dir = workspace.export_dir || (await invoke("get_default_export_dir"));
      try {
        await invoke("open_path_in_os", { path: dir });
      } catch (err) {
        showToast(`Não foi possível abrir a pasta: ${err}`);
      }
    });
    $("#btn-reset-export-dir").addEventListener("click", async () => {
      if (!invoke) return;
      const def = await invoke("get_default_export_dir");
      workspace.export_dir = def;
      $("#setting-export-dir").value = def;
      persistWorkspace();
      showToast("Pasta padrão restaurada.");
    });

    $("#btn-export-workspace").addEventListener("click", () => {
      const omitSecrets = $("#backup-omit-secrets").checked;
      const copy = structuredClone(workspace);
      if (omitSecrets) {
        copy.environments.forEach((env) => {
          env.variables.forEach((v) => {
            if (v.is_secret) v.value = "";
          });
          if (env.tls) {
            env.tls.key_pem = "";
            env.tls.key_filename = "";
          }
        });
      }
      downloadFile(
        `pulse-workspace-${Date.now()}.json`,
        JSON.stringify(copy, null, 2),
        "application/json"
      );
    });

    $("#btn-import-workspace").addEventListener("click", () => $("#backup-import-file").click());
    $("#backup-import-file").addEventListener("change", (e) => {
      const file = e.target.files?.[0];
      if (!file) return;
      const reader = new FileReader();
      reader.onload = () => {
        try {
          const parsed = JSON.parse(String(reader.result || "{}"));
          if (!Array.isArray(parsed.environments) || !Array.isArray(parsed.requests)) {
            showToast("Arquivo não parece ser um backup válido do Pulse.");
            return;
          }
          workspace = {
            active_environment_id: parsed.active_environment_id ?? parsed.environments[0]?.id ?? null,
            environments: parsed.environments,
            requests: parsed.requests,
            health_targets: Array.isArray(parsed.health_targets) ? parsed.health_targets : [],
            history: Array.isArray(parsed.history) ? parsed.history : []
          };
          currentRequest = workspace.requests.length
            ? structuredClone(workspace.requests[0])
            : createBlankRequest();
          selectedEnvId = workspace.active_environment_id || workspace.environments[0]?.id || null;
          persistWorkspace();
          renderAll();
          showToast(`Workspace restaurado (${workspace.requests.length} reqs, ${workspace.environments.length} ambientes).`);
        } catch {
          showToast("Falha ao ler arquivo JSON de backup.");
        }
      };
      reader.readAsText(file);
      e.target.value = "";
    });

    // Endpoint discovery triggers
    $("#btn-api-discover").addEventListener("click", () => {
      const panel = $("#api-discovery-panel");
      if (!panel.classList.contains("hidden") && discoveryCache.api?.endpoints?.length) {
        panel.classList.add("hidden");
        return;
      }
      runEndpointDiscovery("api");
    });
    $("#btn-api-discover-run").addEventListener("click", () => runEndpointDiscovery("api"));
    $("#btn-api-discover-close").addEventListener("click", () => $("#api-discovery-panel").classList.add("hidden"));
    $("#api-discovery-filter").addEventListener("input", (e) => {
      const cached = discoveryCache.api;
      if (cached?.endpoints) renderDiscoveryList("api", cached.endpoints, cached.baseUrl, e.target.value);
    });

    $("#btn-stress-discover").addEventListener("click", () => {
      const panel = $("#stress-discovery-panel");
      if (!panel.classList.contains("hidden") && discoveryCache.stress?.endpoints?.length) {
        panel.classList.add("hidden");
        return;
      }
      runEndpointDiscovery("stress");
    });
    $("#btn-stress-discover-run").addEventListener("click", () => runEndpointDiscovery("stress"));
    $("#btn-stress-discover-close").addEventListener("click", () => $("#stress-discovery-panel").classList.add("hidden"));
    $("#stress-discovery-filter").addEventListener("input", (e) => {
      const cached = discoveryCache.stress;
      if (cached?.endpoints) renderDiscoveryList("stress", cached.endpoints, cached.baseUrl, e.target.value);
    });

    // Security View wiring
    $("#sec-source-select").addEventListener("change", (e) => {
      const found = workspace.requests.find((r) => r.id === e.target.value);
      if (found) {
        $("#sec-method").value = ["GET", "POST", "PUT", "PATCH", "DELETE"].includes(found.method) ? found.method : "GET";
        $("#sec-url").value = found.url;
        if (found.auth && found.auth.type === "bearer") {
          $("#sec-bearer").value = found.auth.token || "";
        }
        refreshAllVariableHighlights();
      }
    });
    $("#btn-sec-discover").addEventListener("click", () => {
      const panel = $("#sec-discovery-panel");
      if (!panel.classList.contains("hidden") && discoveryCache.sec?.endpoints?.length) {
        panel.classList.add("hidden");
        return;
      }
      runEndpointDiscovery("sec");
    });
    $("#btn-sec-discover-run").addEventListener("click", () => runEndpointDiscovery("sec"));
    $("#btn-sec-discover-close").addEventListener("click", () => $("#sec-discovery-panel").classList.add("hidden"));
    $("#sec-discovery-filter").addEventListener("input", (e) => {
      const cached = discoveryCache.sec;
      if (cached?.endpoints) renderDiscoveryList("sec", cached.endpoints, cached.baseUrl, e.target.value);
    });
    $("#btn-run-security").addEventListener("click", executeSecurityAudit);
    $("#btn-run-batch-security").addEventListener("click", executeBatchSecurityAudit);

    // Multi-endpoint security target selector wiring
    $("#btn-sec-add-target").addEventListener("click", () => {
      const url = $("#sec-url").value.trim();
      const method = $("#sec-method").value;
      if (!url) {
        showToast("Digite uma URL em 'Endpoint alvo' para adicionar à lista.");
        return;
      }
      const added = addSecurityTargetUnique({ name: `${method} ${url}`, method, url });
      renderSecurityTargetsList();
      showToast(added ? `Endpoint ${method} ${url} adicionado à lista.` : "Este endpoint já estava na lista (marcado).");
    });

    $("#btn-sec-load-base").addEventListener("click", async () => {
      if (!invoke) {
        showToast("Disponível no aplicativo desktop.");
        return;
      }
      const baseInput = ($("#sec-discovery-base").value || $("#sec-url").value || "{{base_url}}").trim();
      const btn = $("#btn-sec-load-base");
      btn.disabled = true;
      btn.textContent = "Buscando...";
      try {
        const res = await invoke("discover_endpoints", {
          baseUrl: baseInput,
          environment: getActiveEnvironment()
        });
        if (!res.endpoints.length) {
          showToast(res.note);
          return;
        }
        let addedCount = 0;
        res.endpoints.forEach((ep) => {
          const formatted = formatDiscoveredEndpointUrl(res.base_url, ep.path);
          if (
            addSecurityTargetUnique({
              name: `${ep.method} ${ep.path}`,
              method: ep.method,
              url: formatted,
              body_type: ep.sample_body ? "json" : "none",
              body: ep.sample_body || ""
            })
          ) {
            addedCount++;
          }
        });
        renderSecurityTargetsList();
        showToast(`${res.endpoints.length} endpoint(s) carregado(s) da base URL (${addedCount} novos).`);
      } catch (err) {
        showToast(`Erro ao carregar endpoints: ${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = "Todos da Base URL";
      }
    });

    $("#btn-sec-load-collections").addEventListener("click", () => {
      if (!workspace.requests.length) {
        showToast("Nenhuma requisição salva nas coleções.");
        return;
      }
      let addedCount = 0;
      workspace.requests.forEach((r) => {
        if (
          addSecurityTargetUnique({
            name: `${r.method} ${r.name}`,
            method: r.method,
            url: r.url,
            body_type: r.body_type,
            body: r.body
          })
        ) {
          addedCount++;
        }
      });
      renderSecurityTargetsList();
      showToast(`${workspace.requests.length} requisição(ões) das coleções carregada(s) (${addedCount} novas).`);
    });

    $("#btn-sec-check-all").addEventListener("click", () => {
      secTargets.forEach((t) => (t.selected = true));
      renderSecurityTargetsList();
    });
    $("#btn-sec-uncheck-all").addEventListener("click", () => {
      secTargets.forEach((t) => (t.selected = false));
      renderSecurityTargetsList();
    });
    $("#btn-sec-clear-targets").addEventListener("click", () => {
      secTargets = [];
      renderSecurityTargetsList();
    });
    $("#sec-findings-filters").addEventListener("click", (e) => {
      const btn = e.target.closest(".filter-pill");
      if (!btn) return;
      secFilter = btn.dataset.secFilter;
      $$("#sec-findings-filters .filter-pill").forEach((b) => b.classList.toggle("active", b === btn));
      renderSecurityFindings();
    });
    $("#btn-export-sec-pdf").addEventListener("click", async () => {
      if (!invoke) {
        showToast("Inicie via aplicativo desktop para gerar PDF.");
        return;
      }
      if (!lastBatchSecurity && !lastSecurityReport) return;
      const btn = $("#btn-export-sec-pdf");
      btn.disabled = true;
      btn.textContent = "Gerando PDF...";
      try {
        const filename = lastBatchSecurity
          ? `pulse-seguranca-lote-${Date.now()}.pdf`
          : `pulse-seguranca-${Date.now()}.pdf`;
        const savedPath = await invoke("export_security_pdf", {
          exportDir: workspace.export_dir || "",
          filename,
          report: lastBatchSecurity ? null : lastSecurityReport,
          batch: lastBatchSecurity || null
        });
        showToast(`PDF salvo em: ${savedPath}`, {
          label: "Abrir PDF",
          onClick: () => invoke("open_path_in_os", { path: savedPath })
        });
      } catch (err) {
        showToast(`Erro ao gerar PDF de segurança: ${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = "Exportar PDF";
      }
    });
    $("#btn-export-sec-md").addEventListener("click", () => {
      if (lastBatchSecurity) {
        downloadFile(
          `pulse-seguranca-lote-${Date.now()}.md`,
          buildBatchSecurityMarkdown(lastBatchSecurity),
          "text/markdown;charset=utf-8"
        );
        return;
      }
      if (!lastSecurityReport) return;
      downloadFile(
        `pulse-seguranca-${Date.now()}.md`,
        buildSecurityMarkdownReport(lastSecurityReport),
        "text/markdown;charset=utf-8"
      );
    });
    $("#btn-export-sec-json").addEventListener("click", () => {
      const payload = lastBatchSecurity || lastSecurityReport;
      if (!payload) return;
      downloadFile(
        `pulse-seguranca-${Date.now()}.json`,
        JSON.stringify(payload, null, 2),
        "application/json"
      );
    });
    $("#btn-export-sec-html").addEventListener("click", () => {
      if (lastBatchSecurity) {
        downloadFile(
          `pulse-seguranca-lote-${Date.now()}.html`,
          buildBatchSecurityHtmlReport(lastBatchSecurity),
          "text/html"
        );
        return;
      }
      if (!lastSecurityReport) return;
      downloadFile(
        `pulse-seguranca-${Date.now()}.html`,
        buildSecurityHtmlReport(lastSecurityReport),
        "text/html"
      );
    });

    const varTooltip = $("#var-tooltip");
    if (varTooltip) {
      varTooltip.addEventListener("mouseenter", () => {
        if (tooltipHideTimer) {
          clearTimeout(tooltipHideTimer);
          tooltipHideTimer = null;
        }
      });
      varTooltip.addEventListener("mouseleave", () => hideVariableTooltip(false));
    }
    $(".content").addEventListener("scroll", () => {
      hideVariableTooltip(true);
      const ht = $("#help-tooltip");
      if (ht) ht.classList.add("hidden");
    });
    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape") {
        hideVariableTooltip(true);
        const ht = $("#help-tooltip");
        if (ht) ht.classList.add("hidden");
        const modal = $("#new-collection-modal");
        if (modal && !modal.classList.contains("hidden")) {
          modal.classList.add("hidden");
        }
        const cmodal = $("#confirm-modal");
        if (cmodal && !cmodal.classList.contains("hidden")) {
          closeConfirmModal();
        }
      }
    });

    // Unified didactic tooltips for '?' help icons AND every button in the app
    const helpTooltip = $("#help-tooltip");
    if (helpTooltip) {
      let tipTimer = null;
      let activeTipEl = null;

      const positionAndShowTip = (trigger, text) => {
        if (!text) return;
        helpTooltip.textContent = text;
        helpTooltip.classList.remove("hidden");
        const r = trigger.getBoundingClientRect();
        const tt = helpTooltip.getBoundingClientRect();
        let left = r.left + r.width / 2 - tt.width / 2;
        left = Math.max(12, Math.min(left, window.innerWidth - tt.width - 12));
        let top = r.top - tt.height - 8;
        if (top < 12) top = r.bottom + 8;
        helpTooltip.style.left = `${Math.round(left)}px`;
        helpTooltip.style.top = `${Math.round(top)}px`;
      };

      const hideGlobalTip = () => {
        if (tipTimer) {
          clearTimeout(tipTimer);
          tipTimer = null;
        }
        activeTipEl = null;
        helpTooltip.classList.add("hidden");
      };

      const scheduleTip = (trigger) => {
        if (!trigger || trigger === activeTipEl) return;
        // Evita tooltip nativo duplicado no navegador
        if (trigger.hasAttribute("title") && !trigger.dataset.tip) {
          const nativeTitle = trigger.getAttribute("title");
          if (nativeTitle) {
            trigger.dataset.tip = nativeTitle;
            trigger.removeAttribute("title");
          }
        }
        const text = resolveButtonTooltip(trigger);
        if (!text) {
          hideGlobalTip();
          return;
        }
        activeTipEl = trigger;
        if (tipTimer) clearTimeout(tipTimer);
        const delay = trigger.matches(".help-tip") ? 0 : 280;
        if (delay === 0) {
          positionAndShowTip(trigger, text);
        } else {
          tipTimer = setTimeout(() => {
            if (activeTipEl === trigger && document.body.contains(trigger)) {
              positionAndShowTip(trigger, text);
            }
          }, delay);
        }
      };

      document.addEventListener("mouseover", (e) => {
        const trigger = e.target.closest(".help-tip[data-help], button, [data-tip]");
        if (!trigger) {
          hideGlobalTip();
          return;
        }
        scheduleTip(trigger);
      });

      document.addEventListener("mouseout", (e) => {
        if (!activeTipEl) return;
        const related = e.relatedTarget;
        if (!related || !activeTipEl.contains(related)) {
          hideGlobalTip();
        }
      });

      document.addEventListener("focusin", (e) => {
        const trigger = e.target.closest("button");
        if (trigger) scheduleTip(trigger);
      });

      document.addEventListener("focusout", hideGlobalTip);
      document.addEventListener("mousedown", hideGlobalTip);
    }

    // New Collection Modal
    const openNewCollectionModal = () => {
      const modal = $("#new-collection-modal");
      const colInput = $("#modal-collection-name");
      const reqInput = $("#modal-request-name");
      colInput.value = "";
      reqInput.value = "";
      modal.classList.remove("hidden");
      setTimeout(() => colInput.focus(), 30);
    };

    const closeNewCollectionModal = () => {
      $("#new-collection-modal").classList.add("hidden");
    };

    $("#btn-new-request").addEventListener("click", openNewCollectionModal);
    $("#btn-close-col-modal").addEventListener("click", closeNewCollectionModal);
    $("#btn-cancel-col-modal").addEventListener("click", closeNewCollectionModal);
    $("#new-collection-modal").addEventListener("click", (e) => {
      if (e.target === $("#new-collection-modal")) closeNewCollectionModal();
    });

    $("#new-collection-form").addEventListener("submit", (e) => {
      e.preventDefault();
      const colName = $("#modal-collection-name").value.trim();
      if (!colName) {
        $("#modal-collection-name").focus();
        showToast("Informe um nome para a coleção.");
        return;
      }
      const reqName = $("#modal-request-name").value.trim() || "Nova requisição";
      const fresh = createBlankRequest();
      fresh.collection = colName;
      fresh.name = reqName;
      currentRequest = fresh;
      workspace.requests.push(structuredClone(fresh));
      persistWorkspace();
      closeNewCollectionModal();
      renderApiForm();
      renderCollections();
      switchView("api");
      $("#req-url").focus();
      showToast(`Coleção "${colName}" criada!`);
    });

    $("#btn-clear-collections").addEventListener("click", () => {
      if (!workspace.requests.length) return;
      const total = workspace.requests.length;
      openConfirmModal({
        title: "Excluir todas as coleções e requisições?",
        message: `Esta ação removerá permanentemente todas as ${total} requisição(ões) salva(s) na barra lateral.`,
        confirmLabel: "Excluir tudo",
        onConfirm: () => {
          workspace.requests = [];
          currentRequest = createBlankRequest();
          persistWorkspace();
          renderCollections();
          renderApiForm();
          showToast("Todas as coleções e requisições foram excluídas.");
        }
      });
    });

    $("#btn-close-confirm-modal").addEventListener("click", closeConfirmModal);
    $("#btn-cancel-confirm-modal").addEventListener("click", closeConfirmModal);
    $("#confirm-modal").addEventListener("click", (e) => {
      if (e.target === $("#confirm-modal")) closeConfirmModal();
    });
    $("#btn-accept-confirm-modal").addEventListener("click", () => {
      const fn = pendingConfirmAction;
      closeConfirmModal();
      if (fn) fn();
    });

    $("#btn-send-request").addEventListener("click", executeCurrentRequest);
    $("#btn-save-request").addEventListener("click", saveCurrentRequest);

    $("#btn-delete-request").addEventListener("click", () => {
      if (!currentRequest) return;
      deleteRequestById(currentRequest.id);
    });

    $("#btn-copy-curl").addEventListener("click", async () => {
      syncRequestInputsToState();
      let cmd = `curl -X ${currentRequest.method} "${currentRequest.url}"`;
      if (invoke) {
        cmd = await invoke("generate_curl", {
          request: currentRequest,
          environment: getActiveEnvironment()
        });
      }
      try {
        await navigator.clipboard.writeText(cmd);
        showToast("Comando cURL copiado com segredos protegidos.");
      } catch {
        showToast("Não foi possível copiar automaticamente.");
      }
    });

    $("#btn-send-to-stress").addEventListener("click", () => {
      syncRequestInputsToState();
      $("#stress-name").value = `Estresse — ${currentRequest.name}`;
      $("#stress-method").value = ["GET", "POST", "PUT", "PATCH", "DELETE"].includes(currentRequest.method)
        ? currentRequest.method
        : "GET";
      $("#stress-url").value = currentRequest.url;
      refreshAllVariableHighlights();
      switchView("stress");
      showToast("Endpoint carregado no Teste de Estresse.");
    });

    $("#btn-add-param").addEventListener("click", () => {
      currentRequest.params.push({ key: "", value: "", enabled: true });
      renderApiForm();
    });

    $("#btn-add-header").addEventListener("click", () => {
      currentRequest.headers.push({ key: "", value: "", enabled: true });
      renderApiForm();
    });

    $("#auth-type").addEventListener("change", (e) => {
      const t = e.target.value;
      if (t === "bearer") currentRequest.auth = { type: "bearer", token: "" };
      else if (t === "basic") currentRequest.auth = { type: "basic", username: "", password: "" };
      else if (t === "api_key") currentRequest.auth = { type: "api_key", key: "X-API-Key", value: "", location: "header" };
      else currentRequest.auth = { type: "none" };
      renderAuthFields();
    });

    $("#btn-format-json").addEventListener("click", () => {
      try {
        const parsed = JSON.parse($("#req-body").value);
        $("#req-body").value = JSON.stringify(parsed, null, 2);
        currentRequest.body = $("#req-body").value;
        updateBodyEditorHighlight();
        showToast("JSON formatado.");
      } catch {
        showToast("Conteúdo não é um JSON válido.");
      }
    });

    $("#req-body").addEventListener("input", () => {
      if (currentRequest) currentRequest.body = $("#req-body").value;
      updateBodyEditorHighlight();
    });

    $("#req-body").addEventListener("scroll", () => {
      const pre = $("#req-body-highlight");
      const ta = $("#req-body");
      if (pre && ta) {
        pre.scrollTop = ta.scrollTop;
        pre.scrollLeft = ta.scrollLeft;
      }
    });

    $("#req-body").addEventListener("keydown", (e) => {
      if (e.key === "Tab") {
        e.preventDefault();
        const ta = e.target;
        const start = ta.selectionStart;
        const end = ta.selectionEnd;
        ta.value = `${ta.value.slice(0, start)}  ${ta.value.slice(end)}`;
        ta.selectionStart = ta.selectionEnd = start + 2;
        if (currentRequest) currentRequest.body = ta.value;
        updateBodyEditorHighlight();
      }
    });

    $$('input[name="body_type"]').forEach((radio) => {
      radio.addEventListener("change", () => {
        if (currentRequest) currentRequest.body_type = radio.value;
        updateBodyEditorHighlight();
      });
    });

    $("#btn-add-assertion").addEventListener("click", () => {
      currentRequest.assertions.push({
        id: uid("as"),
        target: "status",
        field: null,
        operator: "equals",
        expected: "200",
        enabled: true
      });
      renderAssertionsEditor();
      $("#count-assertions").textContent = currentRequest.assertions.filter((a) => a.enabled).length;
    });

    $("#btn-copy-response").addEventListener("click", async () => {
      if (!lastResponse) return;
      try {
        await navigator.clipboard.writeText(lastResponse.body || "");
        showToast("Corpo da resposta copiado.");
      } catch {
        showToast("Falha ao copiar.");
      }
    });

    // Keyboard shortcut Ctrl+Enter on API view
    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key === "Enter" && $("#view-api").classList.contains("active")) {
        e.preventDefault();
        executeCurrentRequest();
      }
    });

    // Stress View
    $("#stress-source-select").addEventListener("change", (e) => {
      const found = workspace.requests.find((r) => r.id === e.target.value);
      if (found) {
        $("#stress-name").value = `Estresse — ${found.name}`;
        $("#stress-method").value = ["GET", "POST", "PUT", "PATCH", "DELETE"].includes(found.method) ? found.method : "GET";
        $("#stress-url").value = found.url;
        refreshAllVariableHighlights();
      }
    });

    $("#stress-profiles").addEventListener("click", (e) => {
      const card = e.target.closest(".profile-card");
      if (!card) return;
      stressProfile = card.dataset.profile;
      $$("#stress-profiles .profile-card").forEach((c) => c.classList.toggle("active", c === card));
    });

    $("#btn-start-stress").addEventListener("click", startStressTest);
    $("#btn-stop-stress").addEventListener("click", async () => {
      if (invoke && stressRunning) {
        await invoke("stop_load_test");
        showToast("Parando usuários virtuais com segurança...");
      }
    });

    $("#btn-export-stress-pdf").addEventListener("click", async () => {
      if (!invoke) {
        showToast("Inicie via aplicativo desktop para gerar PDF.");
        return;
      }
      if (!lastStressSummary) return;
      const btn = $("#btn-export-stress-pdf");
      btn.disabled = true;
      btn.textContent = "Gerando PDF...";
      try {
        const savedPath = await invoke("export_stress_pdf", {
          exportDir: workspace.export_dir || "",
          filename: `pulse-estresse-${Date.now()}.pdf`,
          summary: lastStressSummary
        });
        showToast(`PDF salvo em: ${savedPath}`, {
          label: "Abrir PDF",
          onClick: () => invoke("open_path_in_os", { path: savedPath })
        });
      } catch (err) {
        showToast(`Erro ao gerar PDF de estresse: ${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = "Exportar PDF";
      }
    });

    $("#btn-export-stress-json").addEventListener("click", () => {
      if (!lastStressSummary) return;
      downloadFile(
        `pulse-estresse-${Date.now()}.json`,
        JSON.stringify(lastStressSummary, null, 2),
        "application/json"
      );
    });

    $("#btn-export-stress-html").addEventListener("click", () => {
      if (!lastStressSummary) return;
      downloadFile(
        `pulse-estresse-${Date.now()}.html`,
        buildStressHtmlReport(lastStressSummary),
        "text/html"
      );
    });

    // Health View
    $("#btn-add-health").addEventListener("click", () => {
      $("#health-form-card").classList.toggle("hidden");
    });
    $("#btn-cancel-health").addEventListener("click", () => {
      $("#health-form-card").classList.add("hidden");
    });
    $("#btn-save-health").addEventListener("click", () => {
      const name = $("#ht-name").value.trim();
      const url = $("#ht-url").value.trim();
      if (!name || !url) {
        showToast("Preencha o nome e a URL da aplicação.");
        return;
      }
      workspace.health_targets.push({
        id: uid("ht"),
        name,
        url,
        expected_status: Number($("#ht-status").value) || 200,
        max_latency_ms: Number($("#ht-latency").value) || 1200,
        keyword: $("#ht-keyword").value.trim()
      });
      $("#ht-name").value = "";
      $("#ht-url").value = "";
      $("#ht-keyword").value = "";
      $("#health-form-card").classList.add("hidden");
      persistWorkspace();
      renderHealthTargets();
      showToast(`Monitor "${name}" adicionado.`);
    });
    $("#btn-run-health").addEventListener("click", runAllHealthChecks);

    // Environments View
    $("#btn-add-env").addEventListener("click", () => {
      const env = {
        id: uid("env"),
        name: `Ambiente ${workspace.environments.length + 1}`,
        variables: [{ key: "base_url", value: "https://", is_secret: false, enabled: true }],
        tls: {
          enabled: false,
          cert_filename: "",
          cert_pem: "",
          key_filename: "",
          key_pem: "",
          ca_filename: "",
          ca_pem: "",
          accept_invalid_certs: false
        }
      };
      workspace.environments.push(env);
      selectedEnvId = env.id;
      persistWorkspace();
      renderTopEnvSelect();
      renderEnvironmentsView();
    });

    // TLS / mTLS wiring in Environments
    const getEditedEnv = () => workspace.environments.find((x) => x.id === selectedEnvId);

    const wireTlsSlot = (slotKey, pemField, fileField, label) => {
      const fileInput = $(`#tls-${slotKey}-file`);
      const pemArea = $(`#tls-${slotKey}-pem`);
      $(`#btn-tls-${slotKey}-upload`).addEventListener("click", () => fileInput.click());
      $(`#btn-tls-${slotKey}-toggle`).addEventListener("click", () => {
        pemArea.classList.toggle("hidden");
        if (!pemArea.classList.contains("hidden")) pemArea.focus();
      });
      $(`#btn-tls-${slotKey}-clear`).addEventListener("click", () => {
        const env = getEditedEnv();
        if (!env) return;
        const tls = ensureEnvTls(env);
        tls[pemField] = "";
        tls[fileField] = "";
        fileInput.value = "";
        persistWorkspace();
        renderTopEnvSelect();
        renderEnvironmentsView();
        showToast(`${label} removido.`);
      });
      fileInput.addEventListener("change", (e) => {
        const file = e.target.files?.[0];
        const env = getEditedEnv();
        if (!file || !env) return;
        const reader = new FileReader();
        reader.onload = () => {
          const text = String(reader.result || "");
          if (!text.includes("-----BEGIN")) {
            showToast("Arquivo não parece estar em formato PEM (esperado '-----BEGIN ...-----').");
            return;
          }
          const tls = ensureEnvTls(env);
          tls[pemField] = text.trim();
          tls[fileField] = file.name;
          tls.enabled = true;
          persistWorkspace();
          renderTopEnvSelect();
          renderEnvironmentsView();
          showToast(`${label} "${file.name}" carregado e ativado!`);
        };
        reader.readAsText(file);
        fileInput.value = "";
      });
      pemArea.addEventListener("input", () => {
        const env = getEditedEnv();
        if (!env) return;
        const tls = ensureEnvTls(env);
        tls[pemField] = pemArea.value.trim();
        if (tls[pemField] && !tls[fileField]) {
          tls[fileField] = "PEM colado manualmente";
        }
        persistWorkspace();
        renderTopEnvSelect();
        renderEnvTlsSection(env);
      });
    };

    wireTlsSlot("cert", "cert_pem", "cert_filename", "Certificado público");
    wireTlsSlot("key", "key_pem", "key_filename", "Chave privada");
    wireTlsSlot("ca", "ca_pem", "ca_filename", "Certificado CA");

    $("#env-tls-enabled").addEventListener("change", (e) => {
      const env = getEditedEnv();
      if (!env) return;
      ensureEnvTls(env).enabled = e.target.checked;
      persistWorkspace();
      renderTopEnvSelect();
      renderEnvironmentsView();
    });

    $("#env-tls-insecure").addEventListener("change", (e) => {
      const env = getEditedEnv();
      if (!env) return;
      ensureEnvTls(env).accept_invalid_certs = e.target.checked;
      persistWorkspace();
      renderTopEnvSelect();
      renderEnvTlsSection(env);
    });

    $("#env-name-input").addEventListener("input", (e) => {
      const env = workspace.environments.find((x) => x.id === selectedEnvId);
      if (env) {
        env.name = e.target.value;
        persistWorkspace();
        renderTopEnvSelect();
        renderEnvironmentsView();
      }
    });

    $("#btn-add-env-var").addEventListener("click", () => {
      const env = workspace.environments.find((x) => x.id === selectedEnvId);
      if (!env) return;
      env.variables.push({ key: "", value: "", is_secret: false, enabled: true });
      persistWorkspace();
      renderEnvironmentsView();
    });

    $("#btn-delete-env").addEventListener("click", () => {
      if (!selectedEnvId) return;
      workspace.environments = workspace.environments.filter((x) => x.id !== selectedEnvId);
      if (workspace.active_environment_id === selectedEnvId) {
        workspace.active_environment_id = workspace.environments[0]?.id ?? null;
      }
      selectedEnvId = workspace.environments[0]?.id ?? null;
      persistWorkspace();
      renderTopEnvSelect();
      renderEnvironmentsView();
      showToast("Ambiente removido.");
    });

    // History View
    $("#history-filters").addEventListener("click", (e) => {
      const btn = e.target.closest(".filter-pill");
      if (!btn) return;
      historyFilter = btn.dataset.filter;
      $$("#history-filters .filter-pill").forEach((b) => b.classList.toggle("active", b === btn));
      renderHistory();
    });

    $("#btn-export-history").addEventListener("click", () => {
      downloadFile(
        `pulse-historico-${Date.now()}.json`,
        JSON.stringify(workspace.history, null, 2),
        "application/json"
      );
    });

    $("#btn-clear-history").addEventListener("click", () => {
      workspace.history = [];
      persistWorkspace();
      renderHistory();
      showToast("Histórico limpo.");
    });

    // Real-time stress ticks from Rust backend
    if (listen) {
      listen("load-test-tick", (event) => {
        const tick = event.payload;
        if (!tick) return;
        stressTimeline.push(tick.point);
        const pct = Math.min(99, Math.round((tick.elapsed_secs / Math.max(1, tick.duration_secs)) * 100));
        $("#stress-progress-fill").style.width = `${pct}%`;
        $("#stress-progress-pct").textContent = `${pct}%`;
        updateStressKpis(tick);
        renderStressChart(stressTimeline);
        renderStatusDistribution(tick.status_counts);
      });
    }
  }

  document.addEventListener("DOMContentLoaded", () => {
    initTheme();
    initTabs();
    wireEvents();
    loadWorkspace();
  });
})();
