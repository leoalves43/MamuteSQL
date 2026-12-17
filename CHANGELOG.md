# Não lançado / Unreleased

- Duplo clique numa tabela abre a tela da tabela: Campos, DDL e Dados (1000 mais recentes pela chave primária). / Double-click a table for its window: Fields, DDL and Data (newest 1000 by primary key).
- Categorias do schema (tabelas, views, funções…) viram pastas que abrem e fecham. / Schema categories are collapsible folders.
- Edição de células no resultado: duplo clique, revisão dos UPDATE e gravação numa transação. / Edit cells in the result grid, review the UPDATEs, save in one transaction.
- Importação de CSV e XLSX para uma tabela, com prévia, mapeamento de colunas e tudo-ou-nada. / CSV and XLSX import with preview, column mapping, all-or-nothing.
- Menu lateral e busca voltam a mostrar os objetos de schemas com funções sobrecarregadas. / Schemas with overloaded functions list their objects again.
- Filtro nos resultados: caixa de condição (como `id > 10 and nome = 'ana'`) e funil em cada coluna, aplicados no servidor sobre o resultado inteiro. Substitui a busca de texto. / Result filtering: condition box and per-column funnel, run on the server.
- Cursor do editor visível no tema escuro. / Editor caret visible in the dark theme.

# MamuteSQL 1.0.0

Primeira versão estável / first stable release. Testado contra PostgreSQL 9.6 e 17.

## Downloads
- **Windows:** `MamuteSQL_1.0.0_x64-setup.exe` (instalador, português/inglês) ou `.msi`.
- **Debian/Ubuntu:** `.deb` (`sudo apt install ./MamuteSQL_1.0.0_amd64.deb`).
- **Fedora:** `.rpm` (`sudo dnf install ./MamuteSQL-1.0.0-1.x86_64.rpm`).
- **Arch Linux:** `.pkg.tar.zst` (`sudo pacman -U mamutesql-1.0.0-1-x86_64.pkg.tar.zst`).
- **Qualquer Linux / any Linux:** `.AppImage`.

## Recursos / Features
- Vários bancos por servidor, alias, túnel SSH. / Many databases per server, aliases, SSH tunnel.
- Abas de consulta, autocompletar por schema, parâmetros `:nome`, formatar SQL, histórico e favoritos.
- Ordenação e filtro nos resultados, visualizador de células, exportação XLSX/CSV/JSON/PDF.
- Plano de consulta (EXPLAIN/ANALYZE); editores de tabela, view, função, sequence, tipos e domínios com script revisável.
- Papéis e permissões, manutenção, gerenciador de instância; tema claro/escuro; PT-BR e EN.
- Assistente de IA opcional via Claude Code ou Codex CLI (só metadados do schema).

## Limitações conhecidas / Known limitations
- IA: sem provedores por API; no Windows ainda não verificada. / AI: no API providers; not verified on Windows.
- Sem DDL de foreign table; mensagens do backend só em inglês.
- Binários do Windows não são assinados: o SmartScreen pode avisar. / Windows binaries are unsigned: SmartScreen may warn.
