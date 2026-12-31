# WriterTrack 0.4.0

Aplicativo desktop local para organizar projetos criativos e acompanhar sessões de escrita.

## Recursos desta versão
- Biblioteca local de projetos com título, categoria, descrição e status.
- Projetos iniciais: O Bairro do Limoeiro Azul, Penumbra RPG, Luar Sangrento, Ordem dos Cangaceiros, Slimon Capture, MoveFIT e As 3 Incursões.
- Associação de arquivos locais aos projetos. O app guarda referências aos arquivos originais; não os move nem altera.
- Abertura de arquivos associados pelo Windows Explorer.
- Leitura de PDF e WDZ para contagem de palavras, frases e páginas.
- Monitoramento local do arquivo de manuscrito selecionado.
- Meta diária, cronômetro e histórico das últimas 300 sessões.
- Banco SQLite local e encerramento explícito do processo ao fechar.

## Segurança e desempenho
- Nenhuma sincronização ou envio de manuscritos para servidores.
- CSP restringe scripts à origem local e bloqueia objetos e frames.
- Limites de tamanho: 128 MB para arquivos PDF/WDZ e 64 MB para script.json dentro do WDZ.
- O monitor acompanha somente a pasta do arquivo escolhido e libera o watcher ao fechar.
- O aplicativo não inicia com o Windows.

## Limitações / validação pendente
- A contagem de páginas em PDF usa marcadores internos do PDF e pode variar em arquivos incomuns.
- O parser WDZ foi desenvolvido para a estrutura WriterSolo observada, mas precisa de validação no executável Windows com mais documentos e casos de edição.
- A biblioteca cataloga caminhos locais; ela não importa automaticamente arquivos que estejam guardados apenas na biblioteca do ChatGPT ou em outro computador.
- A assinatura digital do instalador e uma auditoria antivírus independente não estão incluídas.

## Build
O instalador Windows é compilado pelo GitHub Actions em runner Windows. O usuário final não precisa instalar Rust, Node.js ou Tauri CLI.
