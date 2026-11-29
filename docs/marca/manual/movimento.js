/* Movimento do manual: palavras que sobem, rótulos que se embaralham com
   as letras da marca, blocos que entram em escada ao rolar, a abertura da
   capa e as demonstrações. Os tempos vêm de tokens.css; com menos
   movimento a página fica no estado final e nada aqui anima. */
(function () {
  "use strict";
  var raiz = document.documentElement;
  var anima = raiz.classList.contains("anima") && !window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  function tempo(nome) {
    var valor = getComputedStyle(raiz).getPropertyValue(nome).trim();
    return parseFloat(valor) * (/[^m]s$/.test(valor) ? 1000 : 1) || 0;
  }

  // Cada palavra ganha um recorte próprio para subir de dentro dele.
  function quebrar(el, contador) {
    Array.prototype.slice.call(el.childNodes).forEach(function (no) {
      if (no.nodeType === 3) {
        var pedacos = document.createDocumentFragment();
        no.textContent.split(/(\s+)/).forEach(function (parte) {
          if (!parte) return;
          if (/^\s+$/.test(parte)) { pedacos.appendChild(document.createTextNode(parte)); return; }
          var w = document.createElement("span");
          var wi = document.createElement("span");
          w.className = "w";
          wi.className = "wi";
          wi.textContent = parte;
          wi.style.setProperty("--i", contador.n++);
          w.appendChild(wi);
          pedacos.appendChild(w);
        });
        no.parentNode.replaceChild(pedacos, no);
      } else if (no.nodeType === 1 && no.namespaceURI !== "http://www.w3.org/2000/svg") {
        quebrar(no, contador);
      }
    });
  }
  document.querySelectorAll(".split").forEach(function (el) { quebrar(el, { n: 0 }); });

  // Escada: a ordem entre irmãos marcados vira o atraso de cada um.
  document.querySelectorAll("[data-a]").forEach(function (el) {
    var irmaos = Array.prototype.filter.call(el.parentNode.children, function (f) { return f.hasAttribute("data-a"); });
    el.style.setProperty("--i", Math.min(irmaos.indexOf(el), 6));
  });
  document.querySelectorAll(".desenha").forEach(function (desenho) {
    desenho.querySelectorAll(".la-traco").forEach(function (traco, i) { traco.style.setProperty("--i", i); });
  });

  var letras = (document.querySelector('meta[name="application-name"]') || {}).content || "";
  letras = letras.toUpperCase().replace(/[^A-ZÀ-Ý0-9]/g, "") || "ABC";

  function embaralhar(el) {
    var texto = el.textContent;
    el.classList.add("vis");
    if (!anima) return;
    var duracao = tempo("--duration-emphasis");
    var passo = tempo("--duration-instant");
    var inicio = performance.now();
    var ultimo = -passo;
    function quadro(agora) {
      var p = Math.min((agora - inicio) / duracao, 1);
      if (p === 1 || agora - ultimo >= passo) {
        ultimo = agora;
        var fixas = Math.floor(p * texto.length);
        el.textContent = texto.slice(0, fixas) + texto.slice(fixas).replace(/\S/g, function () {
          return letras.charAt(Math.floor(Math.random() * letras.length));
        });
      }
      if (p < 1) requestAnimationFrame(quadro);
      else el.textContent = texto;
    }
    requestAnimationFrame(quadro);
  }

  function revelar(el) {
    if (el.hasAttribute("data-embaralha")) embaralhar(el);
    else el.classList.add("vis");
  }

  // A capa abre só com CSS; o resto entra quando chega na tela.
  var alvos = document.querySelectorAll("main [data-a], main .split, main [data-embaralha], .desenha");
  if (anima && "IntersectionObserver" in window) {
    var observador = new IntersectionObserver(function (entradas) {
      entradas.forEach(function (e) {
        if (!e.isIntersecting) return;
        revelar(e.target);
        observador.unobserve(e.target);
      });
    }, { rootMargin: "0px 0px -8% 0px", threshold: 0.12 });
    alvos.forEach(function (el) { observador.observe(el); });
  } else {
    alvos.forEach(revelar);
  }

  // Demonstrações: só tocam pelo botão, uma vez por clique.
  function recomecar(el, classe) {
    el.classList.remove(classe, "sai");
    void el.offsetWidth;
    el.classList.add(classe);
  }
  var esperaSaida;
  document.addEventListener("click", function (e) {
    var botao = e.target.closest("[data-tocar]");
    if (!botao) return;
    var palco = document.querySelector('[data-demo="' + botao.getAttribute("data-tocar") + '"]');
    recomecar(palco, botao.getAttribute("data-tocar") === "logo" ? "la-tocar" : "toca");
    if (botao.getAttribute("data-tocar") === "aviso") {
      clearTimeout(esperaSaida);
      esperaSaida = setTimeout(function () { palco.classList.add("sai"); }, tempo("--duration-hold"));
    }
  });
})();
