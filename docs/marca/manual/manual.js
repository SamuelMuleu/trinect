/* Navegação do manual: tema, cabeçalho, barra de leitura, índice, cópia e
   abas. Carrega sem defer: o tema salvo e a classe .anima entram antes da
   primeira pintura, e o resto espera o documento. */
(function () {
  "use strict";
  var raiz = document.documentElement;
  var TEMAS = ["sistema", "claro", "escuro"];
  var VALOR = { claro: "light", escuro: "dark" };

  function lerTema() {
    try { return localStorage.getItem("manual-tema") || "sistema"; } catch (e) { return "sistema"; }
  }
  function aplicarTema(tema) {
    if (VALOR[tema]) raiz.setAttribute("data-theme", VALOR[tema]);
    else raiz.removeAttribute("data-theme");
  }
  aplicarTema(lerTema());
  if (window.matchMedia("(prefers-reduced-motion: no-preference)").matches) raiz.classList.add("anima");

  function quandoPronto(fn) {
    if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", fn);
    else fn();
  }

  window.addEventListener("load", function () {
    requestAnimationFrame(function () { raiz.classList.add("suave"); });
  });

  quandoPronto(function () {
    var topo = document.querySelector(".topo");
    var barra = document.querySelector(".barra");
    var aviso = document.querySelector(".aviso-flut");
    var esperaAviso;

    function avisar(texto) {
      aviso.querySelector("span").textContent = texto;
      aviso.classList.add("on");
      clearTimeout(esperaAviso);
      var hold = parseFloat(getComputedStyle(raiz).getPropertyValue("--duration-hold")) || 0;
      esperaAviso = setTimeout(function () { aviso.classList.remove("on"); }, hold);
    }

    function copiar(texto, mensagem) {
      function reserva() {
        var campo = document.createElement("textarea");
        campo.value = texto;
        campo.setAttribute("readonly", "");
        campo.className = "sprite";
        document.body.appendChild(campo);
        campo.select();
        var ok = false;
        try { ok = document.execCommand("copy"); } catch (e) { ok = false; }
        campo.remove();
        avisar(ok ? mensagem : "Não deu para copiar: selecione e use Ctrl+C");
      }
      if (navigator.clipboard && window.isSecureContext) {
        navigator.clipboard.writeText(texto).then(function () { avisar(mensagem); }, reserva);
      } else {
        reserva();
      }
    }

    // Cabeçalho com sombra e barra de leitura acompanham a rolagem.
    var agendado = false;
    function rolou() {
      agendado = false;
      var y = window.scrollY;
      topo.classList.toggle("rolou", y > 8);
      var total = document.documentElement.scrollHeight - window.innerHeight;
      barra.style.transform = "scaleX(" + (total > 0 ? Math.min(y / total, 1) : 0) + ")";
    }
    window.addEventListener("scroll", function () {
      if (!agendado) { agendado = true; requestAnimationFrame(rolou); }
    }, { passive: true });
    rolou();

    // Índice: marca a seção que ocupa o meio da tela; no celular, a barra
    // de atalhos rola sozinha até deixar o item atual no centro.
    var links = {};
    document.querySelectorAll(".indice a").forEach(function (a) { links[a.getAttribute("href").slice(1)] = a; });
    var grupos = document.querySelector(".indice__grupos");
    function marcar(id) {
      Object.keys(links).forEach(function (chave) { links[chave].removeAttribute("aria-current"); });
      var atual = links[id];
      if (!atual) return;
      atual.setAttribute("aria-current", "true");
      if (grupos.scrollWidth > grupos.clientWidth) {
        grupos.scrollTo({ left: atual.offsetLeft - (grupos.clientWidth - atual.offsetWidth) / 2,
          behavior: raiz.classList.contains("anima") ? "smooth" : "auto" });
      }
    }
    if ("IntersectionObserver" in window) {
      var observador = new IntersectionObserver(function (entradas) {
        entradas.forEach(function (e) { if (e.isIntersecting) marcar(e.target.id); });
      }, { rootMargin: "-45% 0px -50% 0px" });
      document.querySelectorAll("main .secao[id]").forEach(function (s) { observador.observe(s); });
    }

    // Tema: sistema, claro, escuro.
    var botaoTema = document.querySelector("[data-tema]");
    var temaAtual = lerTema();
    function rotularTema() { botaoTema.setAttribute("aria-label", "Tema: " + temaAtual); botaoTema.title = "Tema: " + temaAtual; }
    rotularTema();
    botaoTema.addEventListener("click", function () {
      temaAtual = TEMAS[(TEMAS.indexOf(temaAtual) + 1) % TEMAS.length];
      try { localStorage.setItem("manual-tema", temaAtual); } catch (e) { /* sem armazenamento, o tema vale só nesta visita */ }
      aplicarTema(temaAtual);
      rotularTema();
      avisar("Tema: " + temaAtual);
    });

    // Copiar: hex das amostras, link da seção e código dos tokens.
    document.addEventListener("click", function (e) {
      var amostra = e.target.closest("[data-copiar]");
      if (amostra) { copiar(amostra.getAttribute("data-copiar"), "Copiado " + amostra.getAttribute("data-copiar")); return; }
      var ancora = e.target.closest("[data-copia-link]");
      if (ancora) {
        e.preventDefault();
        var alvo = ancora.getAttribute("href");
        history.replaceState(null, "", alvo);
        copiar(location.href, "Link da seção copiado");
        return;
      }
      if (e.target.closest("[data-copiar-codigo]")) {
        var painel = document.querySelector(".codigo__painel:not([hidden])");
        copiar(painel.textContent, "Copiado " + painel.getAttribute("data-arquivo"));
      }
    });

    // Abas CSS e JSON, com setas do teclado.
    var abas = Array.prototype.slice.call(document.querySelectorAll(".aba-bt"));
    var baixar = document.querySelector("[data-baixar-codigo]");
    function escolher(aba) {
      abas.forEach(function (outra) {
        var ativa = outra === aba;
        outra.setAttribute("aria-selected", String(ativa));
        outra.tabIndex = ativa ? 0 : -1;
        document.getElementById(outra.getAttribute("aria-controls")).hidden = !ativa;
      });
      baixar.setAttribute("href", document.getElementById(aba.getAttribute("aria-controls")).getAttribute("data-arquivo"));
    }
    abas.forEach(function (aba, i) {
      aba.addEventListener("click", function () { escolher(aba); });
      aba.addEventListener("keydown", function (e) {
        if (e.key !== "ArrowRight" && e.key !== "ArrowLeft") return;
        var proxima = abas[(i + (e.key === "ArrowRight" ? 1 : abas.length - 1)) % abas.length];
        escolher(proxima);
        proxima.focus();
      });
    });
  });
})();
