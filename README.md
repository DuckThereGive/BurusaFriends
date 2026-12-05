# Burusa Friends — v0.1.0
Fundação em Rust + egui/eframe 0.31.1. Interface em português, local, sem API ou conta.

## Executar (Windows)
1. Instale Rust estável com rustup (https://rust-lang.org/install), incluindo as ferramentas de compilação C++ do Visual Studio se solicitadas.
2. Extraia o ZIP. Abra a pasta `BurusaFriends` no VS Code ou PowerShell.
3. Execute `cargo run` (ou `cargo run -p burusa_hub`). Na primeira compilação, Cargo baixa as dependências.
4. Para gerar um executável otimizado: `cargo build --release`. O arquivo fica em `target/release/burusa_hub.exe` no Windows.
5. Para verificar o código: `cargo check --workspace`; para os testes de lógica: `cargo test --workspace`.

## Entrega
- Hub com navegação, seis retratos e galeria, usando somente as artes vestidas fornecidas.
- Sala Cidade Dorme: modos espectador e jogador, seleção de personagem, sorteio e visibilidade de papéis.
- Ajuste de escala da interface durante a sessão.
- `burusa_core`: elenco compartilhado; `cidade_dorme`: lógica de sorteio independente; `burusa_hub`: interface e texturas incorporadas ao binário.
- `preview.html`: protótipo visual alternativo em HTML/JS, autossuficiente e abrível no navegador. Não é o aplicativo Rust compilado.

## Limitações e decisões
Não havia compilador Rust/Cargo no ambiente de criação, portanto o projeto nativo não foi compilado nem executado aqui; os testes Rust foram escritos, não executados. A versão 0.31.1 de eframe foi escolhida como base conhecida, não como a mais recente. A interface, os recortes das artes e as cores são propostas iniciais. Personalidades de Reina e Mei ainda provisórias. Não há animações, cenário definitivo, partidas completas, IA, salvamento ou áudio. A votação final deve acontecer quando restarem três, conforme conceito original. Não há imagens de outros minigames.

## Próxima etapa
Separar estado da partida (vivas, papéis, noite, proteção, investigação), memória privada de cada personagem, registro público, fase de discussão e votação final. Não permitir que a IA use informações secretas de outras personagens. Em modo jogador, permitir decisões manuais do papel sorteado. Depois adicionar cenário e expressões específicas.
