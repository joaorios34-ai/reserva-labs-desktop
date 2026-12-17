// Tela local do programa: confere se o site responde e vai para ele. Sem internet, mostra
// "Sem conexão" (a página do site já trata a queda de conexão depois de aberta).
const SITE = 'https://reservaslab049.com.br';

async function abrir() {
  const botao = document.getElementById('tentar');
  botao.disabled = true;
  document.getElementById('abrindo').hidden = false;
  document.getElementById('sem-conexao').hidden = true;
  try {
    await fetch(`${SITE}/api/config`, { mode: 'no-cors', cache: 'no-store', signal: AbortSignal.timeout(15000) });
    location.replace(`${SITE}/app/`);
  } catch {
    document.getElementById('abrindo').hidden = true;
    document.getElementById('sem-conexao').hidden = false;
    botao.disabled = false;
  }
}

document.getElementById('tentar').addEventListener('click', abrir);
abrir();
