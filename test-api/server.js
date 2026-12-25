import http from "node:http";
import { URL } from "node:url";

const HOST = "127.0.0.1";
const PORT = Number(process.env.PORT || 3000);
const EXPECTED_TOKEN = process.env.API_TOKEN || "dev-local-secret";
const startedAt = Date.now();

let nextId = 6;
let totalHits = 0;

const posts = [
  { id: 1, userId: 1, title: "Bem-vindo à API de testes do Pulso", body: "Use este endpoint para testar GET, POST, DELETE e testes de estresse." },
  { id: 2, userId: 1, title: "Validação de contratos JSON", body: "Teste asserções em campos como 0.id e tempo de resposta." },
  { id: 3, userId: 2, title: "Simulação de latência", body: "Experimente GET /slow?ms=400 para testar respostas lentas." },
  { id: 4, userId: 2, title: "Simulação de falhas intermitentes", body: "Experimente GET /flaky?fail_rate=20 no Teste de Estresse." },
  { id: 5, userId: 3, title: "Autenticação Bearer", body: "Teste GET /protected usando o token do ambiente Localhost." }
];

function sendJson(res, statusCode, payload, extraHeaders = {}) {
  const body = JSON.stringify(payload, null, 2);
  res.writeHead(statusCode, {
    "Content-Type": "application/json; charset=utf-8",
    "Content-Length": Buffer.byteLength(body),
    "X-Powered-By": "Pulso-Test-API",
    "Access-Control-Allow-Origin": "*",
    "Access-Control-Allow-Methods": "GET,POST,PUT,PATCH,DELETE,OPTIONS",
    "Access-Control-Allow-Headers": "Content-Type,Authorization,X-API-Key,Accept",
    ...extraHeaders
  });
  res.end(body);
}

function readBody(req) {
  return new Promise((resolve, reject) => {
    const chunks = [];
    let size = 0;
    req.on("data", (chunk) => {
      size += chunk.length;
      if (size > 1024 * 1024) {
        reject(new Error("Payload muito grande (máx 1MB)"));
        req.destroy();
        return;
      }
      chunks.push(chunk);
    });
    req.on("end", () => resolve(Buffer.concat(chunks).toString("utf8")));
    req.on("error", reject);
  });
}

const server = http.createServer(async (req, res) => {
  totalHits += 1;
  const reqUrl = new URL(req.url || "/", `http://${HOST}:${PORT}`);
  const path = reqUrl.pathname.replace(/\/+$/, "") || "/";
  const method = (req.method || "GET").toUpperCase();

  if (method === "OPTIONS") {
    res.writeHead(204, {
      "Access-Control-Allow-Origin": "*",
      "Access-Control-Allow-Methods": "GET,POST,PUT,PATCH,DELETE,OPTIONS",
      "Access-Control-Allow-Headers": "Content-Type,Authorization,X-API-Key,Accept"
    });
    res.end();
    return;
  }

  // Root: índice de endpoints
  if (method === "GET" && path === "/") {
    return sendJson(res, 200, {
      service: "Pulso Test API",
      status: "online",
      uptime_secs: Math.floor((Date.now() - startedAt) / 1000),
      total_requests_served: totalHits,
      endpoints: [
        "GET  /openapi.json",
        "GET  /health",
        "GET  /posts?_limit=5",
        "GET  /posts/:id",
        "POST /posts",
        "DELETE /posts/:id",
        "GET  /headers",
        "GET  /protected  (Authorization: Bearer dev-local-secret)",
        "GET  /slow?ms=350",
        "GET  /flaky?fail_rate=25",
        "GET  /stress?jitter_ms=25"
      ]
    });
  }

  // Especificação OpenAPI 3.0.3 para descoberta automática no Pulso
  if (method === "GET" && path === "/openapi.json") {
    return sendJson(res, 200, {
      openapi: "3.0.3",
      info: {
        title: "Pulso Test API",
        version: "1.0.0",
        description: "API local de testes para validar requisições, saúde e carga no Pulso."
      },
      paths: {
        "/health": {
          get: { summary: "Verifica se a API está saudável e retorna uptime" }
        },
        "/posts": {
          get: { summary: "Lista publicações em memória (aceita ?_limit=5)" },
          post: {
            summary: "Cria uma nova publicação em memória (retorna 201)",
            requestBody: {
              content: {
                "application/json": {
                  example: {
                    title: "Nova publicação via Pulso",
                    body: "Criada automaticamente a partir do OpenAPI",
                    userId: 1
                  }
                }
              }
            }
          }
        },
        "/posts/1": {
          get: { summary: "Busca a publicação de ID 1" },
          delete: { summary: "Remove a publicação de ID 1" }
        },
        "/headers": {
          get: { summary: "Retorna todos os cabeçalhos recebidos na requisição" }
        },
        "/protected": {
          get: { summary: "Endpoint autenticado (requer Bearer dev-local-secret)" }
        },
        "/slow?ms=400": {
          get: { summary: "Simula resposta lenta (400 ms configurável via ?ms=)" }
        },
        "/flaky?fail_rate=25": {
          get: { summary: "Simula 25% de falhas aleatórias (HTTP 500/503)" }
        },
        "/stress?jitter_ms=20": {
          get: { summary: "Endpoint leve otimizado para testes de estresse e alta vazão" }
        }
      }
    });
  }

  // Health Check
  if (method === "GET" && path === "/health") {
    return sendJson(res, 200, {
      status: "ok",
      healthy: true,
      service: "pulso-test-api",
      uptime_secs: Math.floor((Date.now() - startedAt) / 1000),
      requests_served: totalHits,
      timestamp: new Date().toISOString()
    });
  }

  // GET /posts
  if (method === "GET" && path === "/posts") {
    const limitParam = Number(reqUrl.searchParams.get("_limit"));
    const data = Number.isFinite(limitParam) && limitParam > 0 ? posts.slice(0, limitParam) : posts;
    return sendJson(res, 200, data);
  }

  // POST /posts
  if (method === "POST" && path === "/posts") {
    try {
      const raw = await readBody(req);
      const parsed = raw ? JSON.parse(raw) : {};
      const item = {
        id: nextId++,
        userId: Number(parsed.userId) || 1,
        title: String(parsed.title || "Sem título"),
        body: String(parsed.body || ""),
        createdAt: new Date().toISOString()
      };
      posts.unshift(item);
      if (posts.length > 200) posts.pop();
      return sendJson(res, 201, item);
    } catch {
      return sendJson(res, 400, { error: "JSON inválido no corpo da requisição." });
    }
  }

  // GET/DELETE /posts/:id
  const postMatch = path.match(/^\/posts\/(\d+)$/);
  if (postMatch) {
    const id = Number(postMatch[1]);
    const idx = posts.findIndex((p) => p.id === id);
    if (method === "GET") {
      if (idx === -1) return sendJson(res, 404, { error: `Post #${id} não encontrado.` });
      return sendJson(res, 200, posts[idx]);
    }
    if (method === "DELETE") {
      if (idx === -1) return sendJson(res, 404, { error: `Post #${id} não encontrado.` });
      const [removed] = posts.splice(idx, 1);
      return sendJson(res, 200, { deleted: true, item: removed });
    }
  }

  // GET /headers
  if (method === "GET" && path === "/headers") {
    return sendJson(res, 200, {
      method,
      path,
      headers: req.headers,
      query: Object.fromEntries(reqUrl.searchParams.entries())
    });
  }

  // GET /protected
  if (method === "GET" && path === "/protected") {
    const auth = req.headers["authorization"] || "";
    if (auth !== `Bearer ${EXPECTED_TOKEN}`) {
      return sendJson(res, 401, {
        error: "Não autorizado",
        hint: `Envie o cabeçalho 'Authorization: Bearer ${EXPECTED_TOKEN}' (já configurado no ambiente Localhost do Pulso).`
      });
    }
    return sendJson(res, 200, {
      authenticated: true,
      user: "qa-tester",
      message: "Acesso autorizado com sucesso!"
    });
  }

  // GET /slow?ms=350
  if (method === "GET" && path === "/slow") {
    const ms = Math.min(5000, Math.max(0, Number(reqUrl.searchParams.get("ms")) || 350));
    await new Promise((r) => setTimeout(r, ms));
    return sendJson(res, 200, { ok: true, simulated_delay_ms: ms });
  }

  // GET /flaky?fail_rate=25
  if (method === "GET" && path === "/flaky") {
    const failRate = Math.min(100, Math.max(0, Number(reqUrl.searchParams.get("fail_rate")) || 25));
    const roll = Math.random() * 100;
    const jitter = Math.floor(Math.random() * 40);
    await new Promise((r) => setTimeout(r, jitter));
    if (roll < failRate) {
      const code = Math.random() < 0.5 ? 500 : 503;
      return sendJson(res, code, {
        ok: false,
        error: code === 503 ? "Serviço temporariamente sobrecarregado" : "Erro interno simulado",
        fail_rate_pct: failRate
      });
    }
    return sendJson(res, 200, { ok: true, fail_rate_pct: failRate, latency_jitter_ms: jitter });
  }

  // GET /stress?jitter_ms=25
  if (method === "GET" && path === "/stress") {
    const maxJitter = Math.min(2000, Math.max(0, Number(reqUrl.searchParams.get("jitter_ms")) || 20));
    if (maxJitter > 0) {
      const delay = Math.floor(Math.random() * maxJitter);
      await new Promise((r) => setTimeout(r, delay));
    }
    return sendJson(res, 200, {
      ok: true,
      hit: totalHits,
      ts: Date.now()
    });
  }

  return sendJson(res, 404, { error: "Rota não encontrada", path });
});

server.listen(PORT, HOST, () => {
  console.log(`Pulso Test API rodando em http://${HOST}:${PORT}`);
});
