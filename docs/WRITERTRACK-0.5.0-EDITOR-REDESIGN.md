# WriterTrack 0.5.0 — Editor e redesign

## Objetivo

A versão 0.5.0 será uma reformulação ampla do WriterTrack. O produto terá dois ambientes de edição (Manuscrito e Roteiro), navegação reorganizada por contexto e integração entre documentos, projetos, notas, revisão e produtividade.

Esta especificação orienta a implementação. Os itens só serão considerados concluídos após testes automatizados e validação no instalador Windows.

## Princípios de produto

1. Menos navegação entre telas: ferramentas relacionadas devem ficar juntas e disponíveis em painéis contextuais.
2. O documento é o centro do fluxo de escrita; métricas, notas e revisão acompanham o contexto ativo.
3. Salvamento local automático, recuperação após falha e proteção contra sobrescrita são requisitos críticos.
4. Importação/exportação deve preservar conteúdo e formatação na medida suportada por cada formato; limitações devem ser informadas antes de operações destrutivas.
5. A revisão linguística apenas sinaliza e sugere. Nunca modifica o texto sem ação explícita do autor.
6. O aplicativo deve continuar utilizável sem internet, exceto recursos explicitamente online.
7. Usuários finais recebem instalador pronto; ferramentas de desenvolvimento não são pré-requisito.

## Navegação proposta

- **Início:** atividade recente, metas, projetos recentes e ações rápidas.
- **Projetos:** biblioteca, documentos, estrutura, estado e referências.
- **Estúdio:** editor Manuscrito ou Roteiro, com painéis recolhíveis.
- **Organização:** notas, personagens, locais, referências e cartões narrativos.
- **Análise:** estatísticas, revisão linguística, relatórios e produtividade.
- **Histórico:** sessões, versões e recuperação.
- **Configurações:** preferências, aparência, atalhos, privacidade e atualizações.

A busca global e a paleta de comandos (Ctrl+K) devem permitir localizar projetos/documentos e executar ações frequentes sem navegar manualmente.

## Layout do Estúdio

- Barra superior: nome do projeto/documento, estado de salvamento, desfazer/refazer, busca e ações de arquivo.
- Painel esquerdo recolhível: árvore de capítulos ou cenas, outline e cartões.
- Área central: editor e visualização de páginas.
- Painel direito recolhível: propriedades, notas vinculadas, personagens, revisão e estatísticas.
- Barra inferior: palavras, caracteres, páginas (reais ou estimadas claramente identificadas), meta e sessão.
- Os painéis devem lembrar sua largura/visibilidade localmente, com opção de restaurar o layout.

## Modo Manuscrito

### Escopo funcional
- Edição rica de texto: negrito, itálico, sublinhado, tachado, fontes, tamanhos, cor, alinhamento, listas, recuos e espaçamentos.
- Estilos semânticos de parágrafo e títulos hierárquicos.
- Links, imagens, tabelas, citações, notas de rodapé e marcadores.
- Quebras de página/seção, orientação, margens, tamanho do papel, cabeçalho, rodapé e numeração.
- Navegador de títulos/capítulos, sumário e localizar/substituir.
- Modo foco e visualização de impressão.
- Paginação consistente; se a biblioteca escolhida não suportar paginação fiel, implementar/selecionar um mecanismo próprio e não anunciar fidelidade inexistente.

## Modo Roteiro

### Modelo semântico
Cada bloco de roteiro deve ter tipo explícito: scene_heading, action, character, dialogue, parenthetical, transition e shot (opcional). A aparência não deve ser inferida apenas pelo texto digitado.

### Escopo funcional
- Atalhos e conversão contextual entre tipos de bloco.
- Cabeçalhos de cena, ação, personagem, diálogo, parênteses e transições.
- Numeração de cenas opcional.
- Outline de cenas e atos, cartões reordenáveis, sinopses e metadados.
- Cadastro/extração assistida de personagens e locais, sempre revisável.
- Relatório de personagens e estimativa de duração identificada como estimativa.
- Visualização e exportação de roteiro com layout apropriado.

## Arquitetura proposta

### Frontend
- Manter Tauri 2, HTML/CSS/JavaScript e o fluxo atual de build.
- Avaliar Tiptap/ProseMirror como motor de edição principal, usando JavaScript sem exigir migração integral para React.
- Criar uma camada de adaptação WriterTrack para comandos, esquema de documento, atalhos e serialização.
- Separar extensões comuns, extensões de manuscrito e extensões de roteiro.
- Evitar dependência de CDN em runtime: bibliotecas devem ser empacotadas localmente no build.

### Persistência
- SQLite permanece como banco de metadados, projetos, preferências, sessões e histórico.
- Conteúdo do documento será salvo em formato nativo estruturado e versionado, com esquema e migrações explícitos.
- Avaliar armazenamento em arquivos de projeto com gravação atômica e backups rotativos; SQLite pode guardar índice, metadados e histórico.
- Nunca gravar diretamente sobre o arquivo importado original. Importação cria cópia de trabalho ou vínculo explicitamente somente leitura.
- Autosave com debounce e flush ao perder foco/fechar; indicador claro: salvo, salvando ou falha.
- Recovery journal/autosave deve permitir recuperar a última versão válida após encerramento inesperado.

### Importação e exportação
- Criar pipeline por formato com diagnóstico de recursos preservados/perdidos.
- DOCX/ODT/RTF/HTML/MD/TXT/EPUB/PDF/WDZ devem ter matriz de compatibilidade e testes com fixtures reais.
- PDF é formato de exportação/visualização, não formato de edição sem perda.
- WDZ deve ter adaptador dedicado; não presumir equivalência integral entre o modelo nativo e operações WriterSolo.
- Antes de substituir/exportar sobre um destino existente, solicitar confirmação e oferecer cópia/novo nome.

### Integração existente
- Projetos passam a conter documentos e estrutura narrativa.
- Estatísticas derivam do documento ativo e atualizam durante edição.
- Cronômetro associa sessões ao projeto/documento ativo.
- Revisão mostra ocorrências em painel e navega até o trecho; sugestões nunca são aplicadas automaticamente.
- Notas podem ser vinculadas a projeto, documento, capítulo, cena, personagem ou local.
- Histórico registra snapshots e eventos relevantes sem gravar cada tecla como versão permanente.

## Segurança, privacidade e robustez

- Processamento e armazenamento locais por padrão.
- A revisão online deve continuar informando claramente o conteúdo enviado ao LanguageTool.
- CSP deve permitir somente recursos locais e domínios estritamente necessários.
- Validar caminhos, extensões, tamanho, estrutura de arquivos compactados e conteúdo importado.
- Sanitizar HTML importado e bloquear scripts/recursos executáveis.
- Testar arquivos malformados, arquivos grandes, encerramento abrupto e falta de espaço em disco.
- Não alegar criptografia em repouso enquanto ela não estiver implementada e testada.

## Fases de implementação

1. **Fundação:** inventário de recursos atuais, testes de regressão, esquema nativo, persistência atômica, autosave e recuperação.
2. **Redesign:** sistema visual, navegação por contexto, busca global, paleta Ctrl+K e painéis responsivos/recolhíveis.
3. **Manuscrito:** editor rico, estilos, outline, layout/paginação e ferramentas de documento.
4. **Roteiro:** modelo semântico, atalhos, cenas, cartões, atos e relatórios.
5. **Interoperabilidade:** importadores/exportadores, WDZ e matriz de compatibilidade.
6. **Integração:** métricas, sessões, notas, revisão e histórico contextual.
7. **Qualidade e release:** testes automatizados, fixtures, acessibilidade, desempenho, segurança, build Windows, instalação limpa, atualização e migração de dados.

## Critérios de aceitação da 0.5.0

- Criar, editar, salvar, fechar e reabrir documentos de ambos os modos.
- Recuperar conteúdo após encerramento forçado sem corromper o último documento válido.
- Alternar entre projetos e modos sem misturar ou perder conteúdo.
- Usar ferramentas essenciais por teclado e interface.
- Reordenar cenas e capítulos sem perder conteúdo ou referências.
- Importar/exportar formatos declarados com relatório de compatibilidade.
- Confirmar que revisão linguística não modifica o documento.
- Confirmar estatísticas e sessões associadas ao documento/projeto correto.
- Testar documentos grandes e operações de importação malformadas.
- Compilar e instalar no Windows via GitHub Actions, sem toolchain no computador do usuário.
- Validar a atualização a partir de uma versão anterior instalada.

## Política de release

A 0.5.0 só será publicada quando os critérios críticos de persistência, integridade, build e atualização passarem. Recursos que não atingirem qualidade suficiente devem ser explicitamente adiados, não apresentados como concluídos.
