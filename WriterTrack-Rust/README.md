# WriterTrack 0.3.0

Aplicativo desktop Windows para acompanhar a produtividade de escrita, com dados mantidos localmente.

## Recursos desta versão
- Interface desktop com Tauri 2.
- Conexão de um manuscrito PDF.
- Monitoramento local do arquivo para detectar alterações e salvamentos.
- Restauração do último caminho conectado ao reabrir o aplicativo.
- Contagem de palavras, frases aproximadas e caracteres extraídos do PDF.
- Histórico diário de aumentos detectados de palavras e páginas, armazenado em SQLite.
- Meta diária configurável em páginas.
- Cronômetro manual com iniciar, pausar, retomar e zerar.
- Ao fechar a janela, o aplicativo encerra e libera o monitor de arquivos. Não instala serviço, não cria tray e não inicia com o Windows.

## Limitações conhecidas
- **WDZ:** o WriterTrack abre o contêiner ZIP do WriterSolo, lê `script.json` e reconstrói o texto do ramo principal a partir das operações de edição. A contagem de páginas usa o total de páginas salvo nos metadados do projeto. O parser foi desenvolvido e comparado com o PDF de referência enviado: o WDZ resultou em 5.645 palavras e o PDF em 5.643, uma pequena diferença esperada entre extração do texto editável e extração do PDF. O teste de integração no executável Windows ainda depende da conclusão da compilação.
- A contagem de páginas do PDF é heurística e pode falhar em arquivos com estrutura incomum.
- A extração de palavras depende de texto embutido no PDF; documentos digitalizados como imagens exigem OCR, ainda não incluído.
- O histórico registra aumentos observados entre leituras. Edições que removem texto não subtraem produção já registrada.
- O cronômetro é manual; ele não monitora teclado ou atividade em outros aplicativos.

## Build para Windows
O workflow em `.github/workflows/build-windows.yml` compila o instalador NSIS em um runner Windows do GitHub Actions. O usuário final não precisa instalar Rust, Cargo, Tauri CLI ou Node.js.

O instalador é publicado como artefato `WriterTrack-Windows-Installer` quando o workflow termina com sucesso.

## Dados e privacidade
O banco SQLite é armazenado na pasta de dados do aplicativo no Windows. O projeto não implementa telemetria e não envia o manuscrito para o GitHub.
