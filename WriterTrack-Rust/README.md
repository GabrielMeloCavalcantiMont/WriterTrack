# WriterTrack 0.4.0 — notas técnicas

Aplicativo desktop local para organizar projetos criativos e acompanhar sessões de escrita.

Consulte o [README principal](../README.md) para visão geral, estado do projeto, transparência sobre o uso de IA e informações de contribuição.

## Recursos desta versão em desenvolvimento

- Biblioteca local e dinâmica de projetos com título, categoria, descrição e status. A biblioteca começa vazia e é preenchida pelo usuário.
- Associação de arquivos PDF e WDZ a projetos. O app guarda referências aos arquivos originais; não os move nem altera.
- Abertura de arquivos associados pelo Windows Explorer.
- Leitura de PDF e WDZ para contagem de palavras, frases e páginas.
- Monitoramento local do arquivo de manuscrito selecionado.
- Meta diária, cronômetro e histórico das últimas 300 sessões.\n- Painel visual com gráficos de produtividade de palavras, páginas e tempo de sessão.\n- Sequência diária de metas e coleção persistente de conquistas.\n- Primeira interface de revisão linguística integrada ao LanguageTool: lista de ocorrências, categorias, sugestões e prévia com marcações coloridas. O autor sempre corrige o arquivo original manualmente; o app não aplica substituições.
- Banco SQLite local e encerramento explícito do processo ao fechar.

## Segurança e desempenho

- Projetos, sessões e acompanhamento dos arquivos permanecem locais.\n- A revisão linguística é exceção: quando acionada, o texto extraído (limitado a 19.000 caracteres por requisição na implementação atual) é enviado via HTTPS à API pública do LanguageTool. A revisão não é executada silenciosamente antes de o usuário solicitá-la.
- CSP restringe scripts à origem local e bloqueia objetos e frames.
- Limites de tamanho: 128 MB para arquivos PDF/WDZ e 64 MB para `script.json` dentro do WDZ.
- O monitor acompanha somente a pasta do arquivo escolhido e libera o watcher ao fechar.
- O aplicativo não inicia com o Windows.

Estas são medidas implementadas no código, não uma certificação de segurança ou auditoria independente.

## Limitações e validação pendente

- A contagem de páginas em PDF usa marcadores internos do PDF e pode variar em arquivos incomuns.
- O parser WDZ foi desenvolvido para a estrutura WriterSolo observada, mas precisa de validação no executável Windows com mais documentos e casos de edição.
- A biblioteca cataloga caminhos locais; ela não importa automaticamente arquivos que estejam guardados apenas na biblioteca do ChatGPT ou em outro computador.
- A assinatura digital do instalador e uma auditoria antivírus independente não estão incluídas.
- A interface de atualização existe, mas o mecanismo de atualização automática ainda não está configurado.\n- A paginação exibida pela revisão é estimada a partir do texto extraído e requer integração mais precisa com a estrutura de páginas do PDF/WDZ.\n- A reanálise automática só pode refletir alterações depois que o aplicativo externo grava o arquivo e o monitor detecta a atualização.\n- Gráficos e revisão ainda precisam de testes completos no executável Windows; a presença da interface não equivale a validação final.

## Build

O instalador Windows é compilado pelo GitHub Actions em runner Windows. O usuário final não precisa instalar Rust, Node.js ou Tauri CLI. O workflow fica em `.github/workflows/build-windows.yml`.
