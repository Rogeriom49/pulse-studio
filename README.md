# ⚡ Pulse — Estúdio Desktop & CLI de Testes de APIs, Segurança e Estresse

O **Pulse** é um estúdio **100% local**, rápido e didático construído com **Rust + Tauri v2 + Tokio** para centralizar, em um único aplicativo (com interface desktop e modo CLI), todo o ciclo de validação de APIs e aplicações:

- **Testes funcionais** de APIs **REST**, **GraphQL** e **WebSocket**
- **Testes de carga e estresse** com telemetria e gráficos em tempo real
- **Auditoria defensiva de segurança** inspirada no **OWASP API Top 10**
- **Monitoramento de saúde** de aplicações e serviços
- **Ambientes, variáveis e certificados digitais (mTLS)** protegidos em disco via **Windows DPAPI**
- **Relatórios prontos para compartilhar** em **PDF, Markdown, HTML e JSON**

> **Sem nuvem obrigatória e sem telemetria:** suas coleções, tokens, certificados e históricos ficam armazenados exclusivamente no seu computador.

---

## Sumário

- [Para quem é o Pulse?](#para-quem-é-o-pulse)
- [Início Rápido](#início-rápido)
  - [Opção 1: Usar o executável pronto (Windows)](#opção-1-usar-o-executável-pronto-windows)
  - [Opção 2: Rodar em modo desenvolvimento](#opção-2-rodar-em-modo-desenvolvimento)
  - [Testar na prática com a API Local incluída](#testar-na-prática-com-a-api-local-incluída)
- [Guia Didático dos Módulos](#guia-didático-dos-módulos)
  - [1. Testar API (REST & GraphQL)](#1-testar-api-rest--graphql)
  - [2. Cliente WebSocket](#2-cliente-websocket)
  - [3. Teste de Estresse & Carga](#3-teste-de-estresse--carga)
  - [4. Auditoria de Segurança (OWASP API)](#4-auditoria-de-segurança-owasp-api)
  - [5. Saúde de Aplicações](#5-saúde-de-aplicações)
  - [6. Ambientes, Variáveis & Certificados (mTLS)](#6-ambientes-variáveis--certificados-mtls)
  - [7. Histórico & Comparador de Estresse](#7-histórico--comparador-de-estresse)
  - [8. Configurações, Acessibilidade Ocular & Backup](#8-configurações-acessibilidade-ocular--backup)
- [Modo CLI e Automação em CI/CD](#modo-cli-e-automação-em-cicd)
- [Atalhos de Teclado](#atalhos-de-teclado)
- [Estrutura do Projeto & Arquitetura](#estrutura-do-projeto--arquitetura)
- [Build, Testes e Empacotamento](#build-testes-e-empacotamento)
- [Privacidade e Uso Responsável](#privacidade-e-uso-responsável)
- [Licença](#licença)

---

## Para quem é o Pulse?

- **Desenvolvedores Backend/Frontend:** testar rotas REST/GraphQL/WebSocket, inspecionar payloads, importar coleções e validar contratos sem depender de ferramentas pesadas.
- **QA & Engenharia de Testes:** automatizar asserções, rodar coleções em sequência, executar testes orientados a dados (CSV/JSON) e gerar evidências em PDF/HTML.
- **DevOps / SRE / Segurança:** simular picos de tráfego com metas de SLA, checar saúde de serviços, rodar auditorias OWASP API (incluindo BOLA/IDOR) e integrar tudo no CI/CD via CLI.

---

## Início Rápido

### Opção 1: Usar o executável pronto (Windows)

Se você já possui o build compilado na pasta `dist/`, não precisa instalar Rust ou Node.js:

| Arquivo em `dist/` | Como usar |
| --- | --- |
| `dist/Pulse.exe` | **Executável portátil (standalone)** — clique duas vezes para abrir a interface desktop ou chame pelo terminal para usar o modo CLI. |
| `dist/Pulse_0.1.0_x64-setup.exe` | **Instalador NSIS** — instalação rápida guiada no Windows. |
| `dist/Pulse_0.1.0_x64_en-US.msi` | **Instalador MSI** — ideal para ambientes corporativos ou implantação padrão Windows. |

---

### Opção 2: Rodar em modo desenvolvimento

#### Pré-requisitos

- **Rust & Cargo** (via [rustup.rs](https://rustup.rs/))
- **Tauri CLI v2**:
  ```powershell
  cargo install tauri-cli --version "^2"
  ```
- **Microsoft Edge WebView2** (já vem instalado no Windows 10/11)
- **Node.js 18+** *(opcional — necessário apenas se você quiser subir a API local de testes em `test-api/`)*

#### Executando a aplicação

Na raiz da pasta `pulse-studio`:

```powershell
cargo tauri dev
```

Na primeira execução o Cargo compila as dependências Rust; nas execuções seguintes a inicialização é rápida.

---

### Testar na prática com a API Local incluída

O projeto inclui uma API Node.js pronta em `test-api/` (sem dependências externas) pensada para você experimentar **todos** os recursos do Pulse com segurança em `localhost`.

1. Em um terminal, inicie a API local:
   ```powershell
   cd test-api
   npm start
   ```
   Ela ficará disponível em `http://127.0.0.1:3000`.

2. No Pulse, selecione o ambiente **Localhost** no seletor **Ambiente** no canto superior direito (ele já vem pré-configurado com `{{base_url}} = http://127.0.0.1:3000` e `{{api_token}} = dev-local-secret`).

3. Explore os endpoints disponíveis na API local:

| Método e Rota | Para que testar |
| --- | --- |
| `GET /openapi.json` | Testar a **Descoberta Automática de Endpoints** e a **Auditoria em Lote**. |
| `GET /health` | Testar **Saúde de Aplicações** e verificações simples de status + palavra-chave (`ok`). |
| `GET /posts?_limit=5` | Testar **GET**, parâmetros de consulta e validações JSON (`0.id`). |
| `POST /posts` | Testar envio de corpo JSON e **extração de variáveis** da resposta. |
| `GET` / `DELETE /posts/:id` | Testar encadeamento de requisições (*chaining*). |
| `GET /headers` | Inspecionar cabeçalhos recebidos pelo servidor. |
| `GET /protected` | Testar autenticação `Bearer dev-local-secret` e a auditoria **OWASP API2**. |
| `GET /slow?ms=400` | Simular latência controlada para validar timeouts e alertas de lentidão. |
| `GET /flaky?fail_rate=25` | Simular falhas intermitentes (`500`/`503`) no **Teste de Estresse**. |
| `GET /stress?jitter_ms=20` | Endpoint leve otimizado para **Testes de Carga e Alta Vazão (RPS)**. |

---

## Guia Didático dos Módulos

### 1. Testar API (REST & GraphQL)

Módulo principal para construir, enviar, validar e organizar requisições HTTP:

- **Métodos completos:** `GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`, `OPTIONS`.
- **Configuração em abas:** Parâmetros de consulta (`?chave=valor`), Cabeçalhos personalizados, Autenticação (**Bearer Token**, **Basic Auth**, **API Key**) e Corpo (**Sem corpo**, **JSON** com destaque de sintaxe e botão *Formatar JSON*, **GraphQL** com variáveis + **Introspecção de `__schema`**, **Texto** e **Form URL-Encoded**).
- **Validações automáticas (*Assertions*):** verifique automaticamente status HTTP, tempo máximo de resposta, cabeçalhos ou existência/valor de campos JSON (ex.: `0.id`).
- **Extração de variáveis (*Chaining*):** capture um campo JSON da resposta (ex.: `data.token` ou `id`) e salve diretamente em uma variável do ambiente ativo, marcando-a como secreta se necessário.
- **Descoberta automática de endpoints:** clique em **Descobrir endpoints** para ler `/openapi.json`, Swagger ou índices JSON da `{{base_url}}` e preencher rotas com 1 clique.
- **Massa de Dados (CSV / JSON):** execute a mesma requisição várias vezes substituindo `{{coluna}}` a cada linha de uma planilha CSV ou array JSON.
- **Coleções, Importador e Executor:** organize requisições em coleções, importe de **`cURL`**, **Postman Collection v2** ou **OpenAPI/Swagger**, execute toda uma coleção em sequência (*Collection Runner*) e exporte qualquer chamada como **`cURL`** com segredos automaticamente mascarados.

---

### 2. Cliente WebSocket

Teste conexões bidirecionais em tempo real com servidores `ws://` e `wss://`:

- Suporte completo a variáveis de ambiente `{{chave}}` na URL.
- Editor de mensagens com formatação automática de JSON e envio rápido via `Ctrl + Enter`.
- Log ao vivo de mensagens enviadas e recebidas com marcação de horário e indicador visual de conexão ativa na barra lateral.

---

### 3. Teste de Estresse & Carga

Motor assíncrono nativo em **Rust + Tokio** capaz de simular até **500 usuários virtuais concorrentes (VUs)** sem travar a interface:

#### Perfis de Carga disponíveis

| Perfil | Como funciona | Quando usar |
| --- | --- | --- |
| **Constante** | Mantém todos os VUs ativos desde o início até o fim. | Medir estabilidade e vazão sustentada sob carga fixa. |
| **Progressivo (Ramp-up)** | Aumenta os VUs gradualmente durante o tempo de *ramp-up*. | Descobrir em qual volume de usuários a API começa a degradar. |
| **Pico Súbito (Spike)** | Mantém carga leve e dispara todos os VUs de uma vez. | Simular campanhas, viradas de lote ou explosões repentinas de acesso. |

#### Glossário rápido das métricas

- **VUs (Usuários Virtuais):** quantas "pessoas" simultâneas estão chamando a API ao mesmo tempo (`1` a `500`).
- **RPS (Requisições por Segundo):** quantas chamadas a API conseguiu responder a cada segundo (vazão).
- **p50 (Mediana):** tempo em que metade das requisições foi respondida.
- **p95:** 95% das respostas chegaram dentro desse tempo — principal indicador da experiência percebida pelos usuários.
- **p99:** 99% das respostas chegaram dentro desse tempo — revela os piores picos de lentidão (1% mais lento).
- **Think Time (Pausa entre chamadas):** tempo de descanso de cada VU entre requisições (`0 ms` = pressão máxima).
- **Critérios de SLA:** defina `p95 máximo (ms)` e `Erro máximo (%)` para obter aprovação/reprovação automática.

Durante o teste você acompanha o **gráfico em tempo real** de RPS e p95, pode clicar em **Interromper Agora** a qualquer instante para consolidar os dados coletados e exportar o resultado em **PDF** (com gráfico vetorial), **HTML** ou **JSON**.

---

### 4. Auditoria de Segurança (OWASP API)

Realiza verificações **exclusivamente defensivas e não destrutivas**, atribuindo uma nota de **0 a 100** (`Excelente ≥ 85`, `Bom ≥ 65`, `Atenção ≥ 40`, `Crítico < 40`) com descrição, evidência e recomendação prática de correção para cada achado.

#### Modos de execução

1. **Endpoint único:** audita a rota informada no formulário.
2. **Múltiplos endpoints selecionados:** monte uma fila manual, carregue rotas das suas **Coleções** ou da **`{{base_url}}`**, marque/desmarque os alvos desejados e rode todos em paralelo.
3. **Lote completo da Base URL:** descobre todas as rotas disponíveis e gera um relatório consolidado em um clique.

#### Verificações incluídas

| Módulo | Referência OWASP | O que o Pulse verifica |
| --- | --- | --- |
| **Cabeçalhos HTTP e HTTPS** | Boas práticas / TLS | Presença de HSTS, `X-Content-Type-Options: nosniff`, CSP, uso de HTTPS e vazamento de versão do servidor. |
| **Política CORS** | Configuração incorreta | Liberação curinga (`*`) com credenciais ou reflexão insegura de `Origin` externa. |
| **Autenticação & BOLA/IDOR** | OWASP API2 & API1 | Rejeição sem token e com token inválido (API2); quando informado um **Token do Usuário B**, testa se o segundo usuário consegue acessar o mesmo recurso do Usuário A (**BOLA/IDOR**). |
| **Erros Verbosos & Vazamentos** | OWASP API3 | Detecção de stack traces (Java, Python, Node.js), erros SQL (`SQLSTATE`), chaves privadas PEM ou credenciais AWS (`AKIA...`) na resposta. |
| **Rate Limiting** | OWASP API4 | Rajada leve de 15 chamadas para identificar proteção de taxa (`429 Too Many Requests` ou cabeçalhos `X-RateLimit-*`). |
| **Superfície Exposta** | OWASP API9 | Verificação do método `TRACE` habilitado e exposição de caminhos sensíveis como `/.env` e `/actuator`. |

Os relatórios (individuais ou consolidados em lote) podem ser exportados em **PDF, Markdown (`.md`), HTML e JSON**.

---

### 5. Saúde de Aplicações

Monitore múltiplos serviços e endpoints simultaneamente em paralelo:

- Cadastre nome amigável, URL (com suporte a `{{variaveis}}`), status HTTP esperado (ex.: `200`), latência máxima ideal (ex.: `1200 ms`) e palavra-chave obrigatória no corpo (ex.: `ok` ou `healthy`).
- Identifica rapidamente serviços **Online**, **Lentos** ou **Indisponíveis**, além de sinalizar o uso de HTTPS.

---

### 6. Ambientes, Variáveis & Certificados (mTLS)

Organize contextos como **Desenvolvimento**, **Localhost**, **Homologação** e **Produção** sem editar suas requisições manualmente:

- Use `{{chave}}` em URLs, cabeçalhos, autenticação, corpo ou WebSocket.
- Passe o mouse sobre qualquer variável `{{chave}}` para ver seu valor em um tooltip, ou use `Ctrl + Clique` para abrir direto na tela de Ambientes.
- **Certificados Digitais (TLS / mTLS):**
  - **Certificado A1 (`.pfx` / `.p12` com senha):** ideal para integrações como Pix, Open Finance, SEFAZ e e-CAC — sem precisar converter manualmente para PEM.
  - **Formato PEM:** certificado público (`.crt`/`.cer`/`.pem`), chave privada (`.key`/`.pem`) e **CA Raiz customizada** opcional.
  - Opção dedicada para permitir certificados autoassinados em ambientes locais/homologação.
- **Proteção em repouso:** variáveis marcadas como secretas, chaves privadas PEM e certificados `.pfx` + senha são criptografados automaticamente em disco via **Windows DPAPI**.

---

### 7. Histórico & Comparador de Estresse

- Centraliza todas as execuções recentes com filtros por categoria (**Todos**, **Testes de API**, **Estresse & Carga**, **Saúde de Apps**, **Segurança**).
- **Comparador Baseline vs Atual:** selecione 2 execuções de teste de estresse no histórico e clique em **Comparar Estresse** para analisar lado a lado ganhos ou regressões de RPS, latência p95/p99 e taxa de erro.
- Exporte o histórico completo em JSON quando precisar arquivar evidências.

---

### 8. Configurações, Acessibilidade Ocular & Backup

Projetado para longas sessões de trabalho com foco em conforto visual:

- **12 Temas disponíveis:**
  - *Gerais & Conforto Ocular (8):* **Papel Quente**, **Dark Mode**, **Obsidiana Suave**, **Sépia Leitura**, **Floresta Calma**, **Noite Nórdica**, **Dracula** e **Alto Contraste AAA**.
  - *Acessibilidade para Daltonismo (4):* **Protanopia**, **Deuteranopia**, **Tritanopia** e **Acromatopsia**.
- **Tipografia e leitura:** presets de fonte (`14px`, `15.5px`, `17px`) ou tamanho digitável de **`11` a `26px`**, espaçamento de leitura ampliado e opção de **reduzir animações**.
- **Pasta padrão de exportações:** escolha onde salvar todos os relatórios (padrão: `Downloads\Pulse Reports`), com botão para abrir a pasta direto no Explorador de Arquivos.
- **Backup & Compartilhamento do Workspace:** exporte e restaure coleções, ambientes e monitores em `.json`, com a opção ativa por padrão de **omitir variáveis secretas e chaves privadas TLS** ao compartilhar com a equipe.

---

## Modo CLI e Automação em CI/CD

O próprio executável `Pulse.exe` funciona em modo **headless (sem abrir janela)** sempre que recebe os subcomandos `api`, `security`, `stress` ou `--help`.

### Códigos de saída (Exit Codes)

| Código | Significado |
| --- | --- |
| `0` | Sucesso HTTP (`2xx`/`3xx`), SLA de estresse aprovado, ou auditoria de segurança sem achados **Críticos** ou **Altos**. |
| `1` | Erro de rede/HTTP, SLA de estresse reprovado, ou vulnerabilidade **Crítica/Alta** detectada. |

### Referência de comandos e flags

| Subcomando | Flags principais | Exemplo |
| --- | --- | --- |
| `api <URL>` | `--method` / `-X`, `--header` / `-H`, `--bearer`, `--body` | `.\dist\Pulse.exe api http://127.0.0.1:3000/posts -X POST --body '{"title":"Teste"}'` |
| `security <URL>` | `--method` / `-X`, `--header` / `-H`, `--bearer`, `--bearer-b` (BOLA/IDOR), `--batch`, `--pdf`, `--json` | `.\dist\Pulse.exe security http://127.0.0.1:3000 --batch --bearer dev-local-secret --pdf auditoria.pdf --json auditoria.json` |
| `stress <URL>` | `--method` / `-X`, `--header` / `-H`, `--bearer`, `--body`, `--vus` (`1–500`), `--duration` (`2–300` s), `--max-p95`, `--max-err`, `--pdf` | `.\dist\Pulse.exe stress http://127.0.0.1:3000/stress --vus 25 --duration 10 --max-p95 500 --max-err 1 --pdf estresse.pdf` |

### Exemplos rápidos em PowerShell

```powershell
# Ver ajuda completa da CLI
.\dist\Pulse.exe --help

# Teste funcional de API
.\dist\Pulse.exe api http://127.0.0.1:3000/health

# Auditoria de segurança de endpoint autenticado com exportação PDF
.\dist\Pulse.exe security http://127.0.0.1:3000/protected --bearer dev-local-secret --pdf relatorio-seguranca.pdf

# Auditoria em lote de toda a API (descoberta via OpenAPI)
.\dist\Pulse.exe security http://127.0.0.1:3000 --batch --pdf auditoria-lote.pdf

# Teste de estresse com critério de aprovação (SLA)
.\dist\Pulse.exe stress http://127.0.0.1:3000/stress --vus 25 --duration 10 --max-p95 500 --max-err 2 --pdf estresse.pdf
```

### Exemplo em pipeline CI/CD (GitHub Actions - Windows)

```yaml
- name: Validar API, Segurança e Performance com Pulse
  shell: pwsh
  run: |
    .\dist\Pulse.exe api https://staging.exemplo.com/health
    .\dist\Pulse.exe security https://staging.exemplo.com --batch --bearer ${{ secrets.API_TOKEN }} --pdf security-report.pdf
    .\dist\Pulse.exe stress https://staging.exemplo.com/health --vus 20 --duration 15 --max-p95 800 --max-err 1 --pdf stress-report.pdf
```

---

## Atalhos de Teclado

| Atalho | Ação |
| --- | --- |
| `Ctrl + Enter` | Enviar requisição HTTP/GraphQL ou mensagem WebSocket |
| `Ctrl + Clique` em `{{variavel}}` | Abrir a variável diretamente na tela de Ambientes |
| `Tab` | Indentar 2 espaços no editor JSON |
| `Esc` | Fechar modais ou tooltips abertos |

---

## Estrutura do Projeto & Arquitetura

O Pulse utiliza **Tauri v2** com frontend leve em HTML/CSS/JS puro (sem etapa de build frontend) e todo o motor de rede, concorrência, segurança, criptografia e geração de PDF implementado em **Rust nativo**.

```text
pulse-studio/
├── dist/                        # Executável standalone e instaladores prontos (.exe / .msi)
├── ui/                          # Interface desktop (HTML, CSS e JavaScript puro)
│   ├── index.html               # Estrutura das telas, modais e componentes
│   ├── styles.css               # Design system e 12 temas acessíveis
│   └── app.js                   # Lógica de interface, gráficos SVG ao vivo e comunicação Tauri
├── src-tauri/                   # Backend nativo em Rust + Tauri v2
│   ├── Cargo.toml               # Dependências Rust (tauri, tokio, reqwest, serde, etc.)
│   ├── tauri.conf.json          # Configurações da janela, empacotamento e ícones
│   └── src/
│       ├── main.rs              # Ponto de entrada (decide entre modo CLI ou GUI Desktop)
│       ├── lib.rs               # Registro de comandos Tauri (IPC) e integração com o SO
│       ├── cli.rs               # Motor headless de linha de comando (api, security, stress)
│       ├── http_runner.rs       # Execução HTTP/GraphQL, mTLS, asserções e geração de cURL
│       ├── load_tester.rs       # Motor assíncrono de estresse (Constante, Ramp-up, Spike)
│       ├── security_audit.rs    # Auditoria defensiva OWASP API (individual, múltipla e lote)
│       ├── discovery.rs         # Descoberta automática de rotas (OpenAPI/Swagger/índices)
│       ├── health_check.rs      # Monitoramento paralelo de saúde de aplicações
│       ├── importer.rs          # Importador de cURL, Postman Collection v2 e OpenAPI
│       ├── pdf_report.rs        # Gerador nativo de relatórios PDF com gráficos vetoriais
│       ├── crypto_store.rs      # Criptografia em repouso via Windows DPAPI
│       ├── storage.rs           # Persistência local do workspace e pasta de exportações
│       └── models.rs            # Estruturas de dados compartilhadas (Serde)
├── test-api/                    # API Node.js local para testes práticos de todos os módulos
│   ├── package.json
│   └── server.js
├── LICENSE                      # Licença MIT do projeto
└── README.md
```

---

## Build, Testes e Empacotamento

Execute os comandos abaixo a partir da raiz de `pulse-studio`:

```powershell
# 1. Rodar todos os testes unitários do backend Rust
cargo test --offline --manifest-path src-tauri/Cargo.toml

# 2. Gerar build de produção (executável + instaladores .msi e NSIS)
cargo tauri build
```

Após o build, os artefatos são gerados em:

- **Executável standalone:** `src-tauri/target/release/pulse.exe` (distribuído como `dist/Pulse.exe`)
- **Instalador NSIS:** `src-tauri/target/release/bundle/nsis/Pulse_0.1.0_x64-setup.exe`
- **Instalador MSI:** `src-tauri/target/release/bundle/msi/Pulse_0.1.0_x64_en-US.msi`

Para atualizar a pasta `dist/` após um novo build:

```powershell
New-Item -ItemType Directory -Force -Path dist | Out-Null
Copy-Item -Force src-tauri\target\release\pulse.exe dist\Pulse.exe
Copy-Item -Force src-tauri\target\release\bundle\nsis\*.exe dist\
Copy-Item -Force src-tauri\target\release\bundle\msi\*.msi dist\
```

---

## Privacidade e Uso Responsável

- **Armazenamento local:** nenhum dado de coleção, requisição, token ou certificado é enviado a servidores de terceiros.
- **Criptografia em disco:** segredos de ambiente, chaves privadas PEM e certificados `.pfx` + senha são cifrados no Windows usando **DPAPI** vinculada ao usuário local.
- **Uso ético:** execute testes de carga/estresse e auditorias de segurança **exclusivamente** em APIs e ambientes sob sua responsabilidade ou com autorização formal.

---

## Licença

Este projeto está licenciado sob a **Licença MIT** — veja o arquivo [LICENSE](LICENSE) para mais detalhes.
