# WriterTrack

<p align="center">
  <strong>Escreva com foco. Acompanhe seu progresso. Organize seus projetos.</strong>
</p>

<p align="center">
  Aplicativo desktop para Windows voltado a escritores, roteiristas e criadores: acompanhe produtividade, organize manuscritos e encontre oportunidades de revisão sem perder o controle editorial.
</p>

<p align="center">
  <img alt="Windows" src="https://img.shields.io/badge/platform-Windows-0078D6?logo=windows&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/backend-Rust-orange?logo=rust&logoColor=white">
  <img alt="Tauri 2" src="https://img.shields.io/badge/desktop-Tauri%202-24C8D8">
  <img alt="AI developed" src="https://img.shields.io/badge/development-AI--generated%20with%20human%20direction-7B61FF">
  <img alt="Version" src="https://img.shields.io/badge/version-0.4.4-informational">\n  <img alt="Status" src="https://img.shields.io/badge/status-in%20development-orange">
</p>

> **Transparência sobre IA:** este projeto foi desenvolvido com uso intensivo de inteligência artificial. A implementação do código, estrutura, interface, documentação e automação foi produzida por ferramentas de IA a partir das orientações e decisões do responsável pelo projeto. Não é apresentado como software escrito manualmente por uma equipe tradicional. O código permanece aberto para inspeção, testes e contribuições.

## Visão geral

O WriterTrack é um aplicativo local de produtividade de escrita. A proposta é reunir projetos criativos, arquivos de manuscrito, metas e sessões de trabalho em uma interface desktop leve.

O aplicativo foi construído com **Tauri 2**, **Rust**, **JavaScript**, **HTML** e **CSS**. A persistência local utiliza **SQLite**. A biblioteca e o acompanhamento do manuscrito são gerenciados no computador; a revisão linguística é um recurso online opcional.

## Funcionalidades planejadas e implementadas

A linha de desenvolvimento 0.4.0 inclui:

- **Biblioteca dinâmica de projetos:** crie e organize seus próprios livros, roteiros e projetos. A biblioteca começa vazia; nenhum projeto pessoal vem pré-cadastrado.
- **Arquivos vinculados:** associe arquivos PDF, WDZ, DOCX, ODT, RTF, TXT, Markdown, HTML e EPUB aos projetos sem mover ou alterar os originais.
- **Acompanhamento de manuscrito:** selecione um arquivo para acompanhar suas estatísticas.
- **Contagem de texto:** leitura de palavras, frases e páginas em PDF e WDZ.
- **Cronômetro de escrita:** registre sessões de trabalho.
- **Metas diárias:** acompanhe o objetivo de páginas por dia.
- **Histórico:** consulte sessões anteriores e progresso.
- **Armazenamento local:** dados de projetos e sessões ficam em banco SQLite no computador.

> O estado real de cada recurso ainda depende de validação no executável Windows. Consulte a seção [Estado do projeto](#estado-do-projeto).

## Privacidade e segurança

- O processamento dos manuscritos é local.
- O aplicativo não implementa sincronização de manuscritos com um servidor.
- Os arquivos vinculados permanecem no local original; o WriterTrack guarda referências aos caminhos.
- A interface aplica uma Content Security Policy (CSP) restritiva.
- Existem limites de tamanho para arquivos PDF/WDZ e para o conteúdo interno analisado de arquivos WDZ.
- O monitor de arquivo é encerrado ao fechar o aplicativo.

Essas medidas reduzem a superfície de risco, mas **não equivalem a uma auditoria de segurança independente**. Não considere o aplicativo certificado ou livre de vulnerabilidades.

## Estado do projeto

**Versão em desenvolvimento: 0.4.2.** A validação automatizada desta revisão está em andamento.

O projeto está em desenvolvimento e a compilação automatizada para Windows está configurada via GitHub Actions. Estatísticas e revisão linguística estão em implementação e precisam de validação funcional no executável Windows. A validação do parser WDZ em diferentes documentos e a verificação do instalador gerado também permanecem pendentes.

- [Ver compilações do Windows](../../actions/workflows/build-windows.yml)
- [Ver issues](../../issues)
- [Ver pull requests](../../pulls)

### Limitações conhecidas

- A contagem de páginas em PDF utiliza a árvore estrutural do documento; PDFs incomuns ou danificados ainda podem falhar na leitura.
- A leitura de WDZ foi implementada com base na estrutura WriterSolo observada e ainda precisa de testes mais amplos.\n- A paginação da prévia de revisão pode ser estimada e ainda não corresponde necessariamente à paginação visual exata do documento.\n- A revisão online depende da disponibilidade do LanguageTool, pode gerar falsos positivos e analisa somente os primeiros 19.000 caracteres, informando quando o documento excede esse limite.\n- A reanálise depende de o WriterTrack detectar a gravação do arquivo pelo editor externo.
- A biblioteca organiza referências locais; ela não importa automaticamente arquivos de outro computador ou de serviços externos.
- O instalador ainda não possui assinatura digital configurada.
- A tela de atualizações está presente na interface, mas a verificação e instalação automáticas ainda não estão operacionais.

## Instalação e uso

O objetivo é distribuir um instalador Windows pronto, para que o usuário final **não precise instalar Rust, Node.js ou Tauri CLI**.

Enquanto não houver um artefato de release validado, consulte as compilações em [GitHub Actions](../../actions/workflows/build-windows.yml). Um build de CI não deve ser considerado uma versão estável até passar por testes.

## Compilar a partir do código-fonte

Para desenvolvimento, é necessário um ambiente compatível com Tauri 2, Rust e suas dependências de sistema. O workflow de CI em `.github/workflows/build-windows.yml` mostra o processo automatizado usado para gerar o instalador Windows.

A pasta principal do aplicativo é `WriterTrack-Rust/`.

## Tecnologias

| Camada | Tecnologia |
|---|---|
| Aplicativo desktop | Tauri 2 |
| Backend | Rust |
| Interface | HTML, CSS e JavaScript |
| Banco de dados | SQLite (rusqlite) |
| PDF | pdf-extract |
| WDZ | Leitura do pacote ZIP e de `script.json` |
| CI | GitHub Actions |

## Estrutura do repositório

```text
WriterTrack/
├── .github/
│   └── workflows/
│       └── build-windows.yml
├── WriterTrack-Rust/
│   ├── src/             # Interface do aplicativo
│   ├── src-tauri/       # Backend Rust e configuração Tauri
│   └── README.md        # Notas técnicas do aplicativo
└── README.md
```

## Contribuições

Relatos de bugs, sugestões e pull requests são bem-vindos. Como o projeto utiliza código gerado com IA, contribuições que acrescentem testes, revisem segurança, melhorem acessibilidade ou validem o comportamento real do aplicativo são especialmente úteis.

Antes de abrir uma issue, informe a versão utilizada, a versão do Windows e os passos para reproduzir o problema.

## Licença

Nenhuma licença open source foi definida neste repositório até o momento. A publicação do código não concede automaticamente permissão para redistribuição, modificação ou uso comercial. Uma licença deverá ser escolhida pelo responsável antes de o projeto ser tratado como open source sob termos específicos.


## Formatos acompanhados (0.4.4)

O monitor de manuscritos reconhece PDF, WDZ (WriterSolo), DOCX, ODT, RTF, TXT, Markdown (MD), reStructuredText (RST), LaTeX (TEX), CSV, HTML e EPUB. Formatos pagináveis como PDF e WDZ fornecem páginas do documento; nos formatos de texto, a quantidade de páginas é uma estimativa baseada em aproximadamente 300 palavras por página. O monitor local detecta alterações quando o aplicativo de origem grava o arquivo. Acompanhamento de documentos ainda não salvos e integração ao vivo com Google Docs exigem conectores próprios e não são prometidos nesta versão.
