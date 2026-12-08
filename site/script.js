const STORAGE_KEY = "dockyard-site-language";

const translations = {
  en: {
    title: "A dock that takes the place of the Windows taskbar.",
  },
  "pt-BR": {
    eyebrow: "App desktop para Windows · Tauri 2 · Rust · React",
    title: "Um dock que ocupa o lugar da barra de tarefas do Windows.",
    lead: "Apps fixados e abertos com prévias ao vivo, espaços de trabalho por monitor, widgets, um lançador e temas, num dock que devolve a barra nativa exatamente como estava quando fecha.",
    download: "Baixar para Windows",
    source: "Código-fonte",
    meta: "Versão 1.1.1 · gratuito para uso pessoal · Windows 11",
    shotAlt:
      "Janela de Configurações do Dockyard com os temas do dock e os estilos da barra",
    featuresTitle: "O que ele faz",
    f1Title: "Substitui a barra de tarefas",
    f1Text:
      "Reserva a borda da tela, esconde a barra nativa e a devolve exatamente como estava, de qualquer jeito que o programa termine.",
    f2Title: "Apps e janelas",
    f2Text:
      "Apps fixados e abertos, prévias ao vivo das janelas, o mesmo menu de botão direito da barra do Windows e arrastar entre o dock e as pastas.",
    f3Title: "Espaços de trabalho",
    f3Text:
      "Cada espaço guarda os seus itens e as suas janelas por monitor, com troca pelas bolinhas, pela roda do mouse ou por Ctrl+Alt+1…9.",
    f4Title: "Widgets",
    f4Text:
      "Relógio, nota, CPU e memória, atividade de rede, calendário, contagem regressiva, Pomodoro, lista de tarefas e outros, cada um com o seu painel.",
    f5Title: "Lançador",
    f5Text:
      "Alt+Espaço abre apps, contas, conversão de unidades e moedas, busca na web por palavra-chave, arquivos, janelas abertas e o histórico da área de transferência.",
    f6Title: "Do seu jeito",
    f6Text:
      "17 estilos de barra, temas, 18 pacotes de ícones embutidos e os seus próprios, português e inglês, e atualização automática.",
    buildTitle: "Como é construído",
    b1Title: "Duas camadas com fronteira clara",
    b1Text:
      "A interface é React e TypeScript; tudo o que fala com o Windows fica em Rust, atrás de comandos do Tauri 2 com permissões mínimas. Um widget que falha nunca derruba o app.",
    b2Title: "Decisões escritas",
    b2Text:
      "12 registros de decisão de arquitetura e 34 specs, uma por fase, dizem o que foi decidido e por quê antes do código.",
    b3Title: "Testado a cada push",
    b3Text:
      "Vitest e Testing Library no frontend, cargo test e clippy no Rust, e testes de ponta a ponta com WebdriverIO num build isolado que nunca toca nos seus dados.",
    b4Title: "Dados locais, atualização assinada",
    b4Text:
      "Configurações e widgets ficam em SQLite no seu computador. As versões saem de uma tag, e cada pacote de atualização é assinado e conferido pelo app antes de instalar.",
    by: "Um projeto independente de",
    disclaimer:
      "O PrimoDock serviu de inspiração para eu criar o meu próprio dock e resolver os problemas do meu dia a dia.",
  },
};

const originals = new Map();
document
  .querySelectorAll("[data-i18n]")
  .forEach((el) => originals.set(el, el.textContent));
document
  .querySelectorAll("[data-i18n-alt]")
  .forEach((el) => originals.set(el, el.getAttribute("alt")));

const apply = (language) => {
  const dict = translations[language] || {};
  const isPt = language === "pt-BR";
  document.documentElement.lang = isPt ? "pt-BR" : "en";
  document.title = isPt
    ? "Dockyard — um dock para o Windows"
    : "Dockyard — a dock for Windows";
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    el.textContent = (isPt && dict[el.dataset.i18n]) || originals.get(el);
  });
  document.querySelectorAll("[data-i18n-alt]").forEach((el) => {
    el.setAttribute(
      "alt",
      (isPt && dict[el.dataset.i18nAlt]) || originals.get(el),
    );
  });
  document.querySelectorAll("[data-lang]").forEach((b) => {
    b.setAttribute("aria-pressed", String(b.dataset.lang === language));
  });
};

document.querySelectorAll("[data-lang]").forEach((button) => {
  button.addEventListener("click", () => {
    apply(button.dataset.lang);
    try {
      localStorage.setItem(STORAGE_KEY, button.dataset.lang);
    } catch {
      // Storage may be blocked; switching still works for this visit.
    }
  });
});

const readStored = () => {
  try {
    return localStorage.getItem(STORAGE_KEY);
  } catch {
    return null;
  }
};
const stored = readStored();
const preferred =
  stored ||
  (navigator.language && navigator.language.startsWith("pt") ? "pt-BR" : "en");
apply(preferred);
