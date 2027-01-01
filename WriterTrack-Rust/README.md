# WriterTrack 0.4.4 — notas técnicas

Aplicativo desktop Windows para organizar projetos criativos e acompanhar produtividade e revisão de manuscritos.

## Recursos desta versão
- Interface desktop com Tauri 2.
- Conexão de manuscritos PDF, WDZ, DOCX, ODT, RTF, TXT, Markdown, RST, LaTeX, CSV, HTML e EPUB.
- Monitoramento local do arquivo para detectar alterações e salvamentos.
- Restauração do último caminho conectado ao reabrir o aplicativo.
- Contagem de palavras, frases aproximadas e caracteres extraídos do PDF.
- Histórico diário de aumentos detectados de palavras e páginas, armazenado em SQLite.
- Meta diária configurável em páginas.\n- Biblioteca dinâmica de projetos e associação de arquivos PDF/WDZ sem mover os originais.\n- Gráficos de produtividade, sequência diária de metas e coleção de conquistas.\n- Revisão linguística online opcional com LanguageTool, prévia destacada por categoria e sugestões não destrutivas. O autor edita o manuscrito original manualmente.
- Cronômetro manual com iniciar, pausar, retomar e zerar.
- Ao fechar a janela, o aplicativo encerra e libera o monitor de arquivos. Não instala serviço, não cria tray e não inicia com o Windows.

## Limitações conhecidas
- **WDZ:** o WriterTrack abre o contêiner ZIP do WriterSolo, lê `script.json` e reconstrói o texto do ramo principal a partir das operações de edição. A contagem de páginas usa o total de páginas salvo nos metadados do projeto. O parser foi comparado com um PDF de referência, mas ainda precisa de testes mais amplos no executável Windows.
- A contagem de páginas do PDF utiliza a árvore estrutural do documento, em vez de procurar marcadores no conteúdo bruto.
- A extração de palavras depende de texto embutido no PDF; documentos digitalizados como imagens exigem OCR, ainda não incluído.
- O histórico registra aumentos observados entre leituras. Edições que removem texto não subtraem produção já registrada. O histórico diário completo é consultado para calcular sequências longas.
- O cronômetro é manual; ele não monitora teclado ou atividade em outros aplicativos.\n- A revisão online envia os primeiros 19.000 caracteres do texto extraído à API pública do LanguageTool quando acionada pelo usuário; a interface informa quando o restante não foi analisado.\n- A paginação da prévia de revisão ainda é estimada; não deve ser tratada como localização visual exata em todos os formatos.\n- A reanálise depende de o monitor detectar uma gravação do arquivo feita pelo editor externo.\n- Gráficos e revisão precisam de testes funcionais completos no executável Windows.

## Build para Windows
O workflow em `.github/workflows/build-windows.yml` compila o instalador NSIS em um runner Windows do GitHub Actions. O usuário final não precisa instalar Rust, Cargo, Tauri CLI ou Node.js.

O instalador é publicado como artefato `WriterTrack-Windows-Installer` quando o workflow termina com sucesso.

## Dados e privacidade
O banco SQLite é armazenado na pasta de dados do aplicativo no Windows. O projeto não implementa telemetria e não envia o manuscrito para o GitHub.

## Limites de atualização

O monitor local acompanha gravações do arquivo no disco. Formatos de texto têm paginação estimada (300 palavras por página). Alterações ainda não salvas em editores externos não são visíveis ao monitor de arquivos. A integração Google Docs em tempo quase real requer autenticação OAuth e uso da API oficial; a API não expõe um evento de cada tecla digitada.
