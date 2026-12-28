# MamuteSQL 2.8.1

Várias abas de consulta e correção para SQL grande. / Several query tabs and a fix for large SQL.

## Novidades / New
- **Várias abas de consulta por banco**: botão **+ Nova consulta** ou **Ctrl+N**; duplo clique renomeia; o botão direito fecha todas de um banco. / **Several query tabs per database**: **+ New query** button or **Ctrl+N**; double click renames; right click closes all of a database.

## Correções / Fixed
- **SQL muito grande** não estoura mais o armazenamento do histórico (`QuotaExceededError`). As entradas antigas que não cabem são descartadas. / **Very large SQL** no longer overflows the history storage. Old entries that do not fit are dropped.

# MamuteSQL 2.8.0

DDL completo e colunas ajustáveis. / Complete DDL and adjustable columns. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **DDL da tabela completo**: sequences, collations, dono, permissões, comentários, rules, policies, particionamento, herança e opções de armazenamento. Ficam de fora as funções, os tipos e os roles de que a tabela depende.
  / **Complete table DDL**: sequences, collations, owner, privileges, comments, rules, policies, partitioning, inheritance and storage options. The functions, types and roles the table depends on are not included.
- **Grade de resultados**: arraste a borda do cabeçalho para mudar a largura; o botão direito ajusta uma coluna ou todas ao texto. / **Result grid**: drag a header edge to resize; right click fits one column or all to their text.

## Correções / Fixed
- **Enter** no editor mantém o recuo da linha. / **Enter** in the editor keeps the indentation of the line.

# MamuteSQL 2.7.0

Construtor de consultas completo. / Complete query builder. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Construtor de consultas**: views e views materializadas, tabelas de vários schemas, a mesma tabela duas vezes, junções à direita e completa, funções nas colunas, condições sobre totais, `UNION` e subconsultas (como tabela ou em condições).
  / **Query builder**: views and materialized views, tables of several schemas, the same table twice, right and full joins, functions on columns, conditions on totals, `UNION` and subqueries (as a table or in conditions).

## Correções / Fixed
- **Painel de detalhes**: cancela no servidor as consultas que não interessam mais, usa conexão própria e não consulta nada enquanto está fechado. / **Detail panel**: cancels on the server the queries no longer needed, has its own connection and asks nothing while closed.

# MamuteSQL 2.6.1

## Correções / Fixed
- **Esc e depois Tab** no editor leva ao resultado, ou ao botão **Executar** quando não há resultado, em vez do menu Arquivo. / **Esc then Tab** in the editor goes to the result, or to **Run** when there is none, instead of the File menu.

# MamuteSQL 2.6.0

Construtor de consultas e configuração do servidor. / Query builder and server configuration. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Construtor de consultas** (menu de um schema, **Montar consulta…**): escolha tabelas e colunas, condições, totais, ordem e limite. Tabelas ligadas por chave estrangeira se juntam sozinhas. O SQL aparece enquanto você monta e vai para o editor; nada é executado.
  / **Query builder** (a schema's menu, **Build a query…**): pick tables and columns, conditions, totals, order and limit. Tables linked by a foreign key join by themselves. The SQL shows as you build and opens in the editor; nothing is run.
- **Configuração do servidor** (menu Ferramentas): todos os parâmetros com descrição; alterar ou voltar ao padrão mostra o SQL antes (ALTER SYSTEM) e recarrega a configuração.
  / **Server configuration** (Tools menu): every setting with its description; changing or resetting one shows the SQL first (ALTER SYSTEM) and reloads the configuration.
- **pg_hba.conf** na mesma janela (PostgreSQL 10 ou mais novo para salvar): o arquivo atual é copiado ao lado, o novo é conferido pelo servidor e uma conexão é testada; se algo falhar, o anterior volta.
  / **pg_hba.conf** in the same window (PostgreSQL 10 or newer to save): the current file is copied beside it, the new one is checked by the server and a connection is tried; if anything fails, the previous one comes back.

## Correções / Fixed
- O monitor de SQL agora mascara também senhas escritas com `$$…$$` ou com comentário antes. / The SQL monitor now also masks passwords written as `$$…$$` or after a comment.
- **Esc e depois Tab** sai do editor mesmo quando o Esc fechou as sugestões ou desfez uma seleção. / **Esc then Tab** leaves the editor even when Esc closed the suggestions or collapsed a selection.

# MamuteSQL 2.5.0

Detalhes das linhas, monitor de SQL e correção do Tab. / Row details, SQL monitor and a Tab fix. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Painel de detalhes** na janela da tabela (botão **Detalhes**, quando outra tabela aponta para ela): ao selecionar uma linha, uma aba por chave estrangeira mostra as linhas que apontam para ela, com a contagem. Abaixo, as tabelas "pai" da linha: um clique abre o pai já filtrado; duplo clique numa linha filha abre a tabela dela naquela linha. A altura do painel se arrasta e fica lembrada. Só lê, então funciona em conexões somente leitura.
  / **Details panel** in the table window (the **Details** button, when another table points at it): selecting a row shows one tab per foreign key with the rows that point to it, and their count. Below, the row's parents: a click opens the parent already filtered; double clicking a child row opens its table on that row. The panel height can be dragged and is remembered. It only reads, so it works on read-only connections.
- **Monitor de SQL** (menu Ferramentas): cada comando que o app manda ao servidor, na hora, com hora, tipo, duração, linhas e texto; erros e comandos lentos (1 s ou mais) marcados; filtro por texto, conexão, tipo e só erros; Pausar, Limpar, copiar e abrir no editor. Só grava enquanto a janela está aberta, fica na memória (últimos 1000) e senhas de comandos como CREATE ROLE ficam mascaradas.
  / **SQL monitor** (Tools menu): every command the app sends to the server, as it happens, with time, kind, duration, rows and text; errors and slow commands (1 s or more) marked; filters by text, connection, kind and only errors; Pause, Clear, copy and open in editor. It records only while its window is open, keeps the last 1000 in memory, and passwords in commands such as CREATE ROLE are masked.

## Correções / Fixed
- No editor de SQL, **Tab** agora indenta (e Shift+Tab recua) em vez de sair do editor. / In the SQL editor, **Tab** now indents (and Shift+Tab outdents) instead of leaving the editor.

# MamuteSQL 2.4.0

Copiar tabelas entre schemas. / Copy tables between schemas. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Copiar tabelas** (menu de um schema): escolha o banco e o schema de destino (podem ser de outro banco do mesmo servidor), marque as tabelas, com ou sem as linhas, chaves e índices, e chaves estrangeiras entre as tabelas copiadas. Revisar mostra o SQL exato e quantas linhas passam. Tudo roda numa transação: se algo falhar ou você cancelar, o destino fica como estava.
  / **Copy tables** (a schema's menu): pick the target database and schema (it may be another database of the same server), tick the tables, with or without rows, keys and indexes, and foreign keys between the copied tables. Review shows the exact SQL and how many rows move. It all runs in one transaction: if anything fails or you cancel, the target stays as it was.
- Tabelas que já existem no destino são puladas, nunca alteradas; dá para dar outro nome à cópia. Colunas serial/identity continuam depois do maior valor copiado. / Tables already in the target are skipped, never changed; a copy can be renamed. Serial and identity columns continue after the highest copied value.
- Em produção é preciso digitar o nome do schema de destino; conexões somente leitura não podem copiar. / On production you must type the target schema name; read-only connections cannot copy.

# MamuteSQL 2.3.0

Diagrama ER. / ER diagram. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Diagrama ER** (menu de um schema): cada tabela vira uma caixa com colunas e tipos, chaves primárias (PK) e estrangeiras (FK) marcadas, e uma linha para cada chave estrangeira, inclusive para tabelas de outro schema. Arraste as caixas, mova e dê zoom, e dê duplo clique numa tabela para abri-la. O filtro mostra só as tabelas que combinam e as ligadas a elas; acima de 200 tabelas o app pergunta antes de desenhar tudo.
  / **ER diagram** (a schema's menu): each table is a box with its columns and types, primary (PK) and foreign (FK) keys marked, and a line for every foreign key, including to tables of another schema. Drag boxes, pan and zoom, and double click a table to open it. The filter shows only matching tables and the ones linked to them; above 200 tables the app asks before drawing everything.
- **Salvar como SVG** e **Copiar como imagem** (PNG). / **Save as SVG** and **Copy as image** (PNG).
- Só lê o catálogo, então funciona em conexões somente leitura. / It only reads the catalog, so it works on read-only connections.

## Como atualizar / Upgrading
A partir da 1.2.0, use **Ajuda → Verificar atualizações**. Em `deb`, `rpm` e Arch, instale o pacote do mesmo tipo por cima.
/ From 1.2.0, use **Help → Check for updates**. On `deb`, `rpm` and Arch, install the same package type over it.

# MamuteSQL 2.2.0

Comparar schemas. / Compare schemas. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Comparar schemas** (menu Ferramentas, ou o menu de um schema): escolha origem e destino entre os bancos do servidor e veja o que só existe de um lado ou é diferente em tabelas, colunas, restrições, índices, views, funções, triggers e sequences, com as duas definições lado a lado.
  / **Compare schemas** (Tools menu, or a schema's menu): pick a source and a target among the server's databases and see what exists on one side only or differs in tables, columns, constraints, indexes, views, functions, triggers and sequences, with both definitions side by side.
- **Gerar script**: monta o SQL que deixa o destino igual à origem a partir das diferenças marcadas, na ordem certa (dependências), dentro de uma transação. O script abre no editor; nada é executado sozinho. O que só existe no destino (remoções) começa desmarcado e vem sinalizado no script.
  / **Generate script**: builds the SQL that makes the target match the source from the ticked differences, in dependency order, inside one transaction. It opens in the editor; nothing runs by itself. What exists only in the target (removals) starts unticked and is marked in the script.
- Só lê o catálogo, então funciona em conexões somente leitura. / It only reads the catalog, so it works on read-only connections.

## Como atualizar / Upgrading
A partir da 1.2.0, use **Ajuda → Verificar atualizações**. Em `deb`, `rpm` e Arch, instale o pacote do mesmo tipo por cima.
/ From 1.2.0, use **Help → Check for updates**. On `deb`, `rpm` and Arch, install the same package type over it.

# MamuteSQL 2.1.0

Alterar e excluir colunas, e uma barra lateral mais limpa. / Change and drop columns, and a cleaner sidebar. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Alterar coluna** e **Excluir coluna** pelo botão direito na aba Campos (ou no botão Coluna), mostrando o SQL antes. Ao excluir, aparecem as restrições e os índices que vão junto, e o nome da coluna precisa ser digitado.
  / **Change column** and **Drop column** from the right-click menu of the Fields tab (or the Column button), showing the SQL first. A drop lists the constraints and indexes that go with it and asks for the column name.

## Mudança / Change
- Saíram da barra lateral as seções **Recentes** e **Resultados no servidor**. No lugar delas, a busca passa a procurar em todos os schemas (a partir de duas letras) e mostra na árvore os que têm resultado; a pesquisa por nome de coluna deixou de existir.
  / The **Recent** and **Matches on the server** sections are gone. Instead, the search box now looks in every schema (from two letters) and lists in the tree those with a match; searching by column name is no longer available.

## Como atualizar / Upgrading
A partir da 1.2.0, use **Ajuda → Verificar atualizações**. Em `deb`, `rpm` e Arch, instale o pacote do mesmo tipo por cima.
/ From 1.2.0, use **Help → Check for updates**. On `deb`, `rpm` and Arch, install the same package type over it.

# MamuteSQL 2.0.0

Sugestões de quem usa no dia a dia. / Suggestions from daily use. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Barra lateral redimensionável**: arraste a borda; a largura fica guardada e o duplo clique restaura. O nome completo aparece ao passar o mouse.
  / **Resizable sidebar**: drag its border; the width is remembered and a double click restores it. Full names show on hover.
- **Digite para filtrar**: com um item da lista selecionado, o que você digita filtra a lista. `Esc` limpa.
  / **Type to filter**: with an item of the sidebar focused, typing filters the list. `Esc` clears.
- **Restrições e índices** na janela da tabela (chaves, unique, check, exclusão), e o comentário da tabela no topo.
  / **Constraints and indexes** in the table window (keys, unique, check, exclusion), and the table comment at the top.
- **Nova coluna** pelo botão direito na aba Campos, mostrando o SQL antes de executar.
  / **New column** from the right-click menu of the Fields tab, showing the SQL before it runs.

## Mudança / Change
- O menu do botão direito do navegador (Voltar, Recarregar) não abre mais; nos campos de texto e no editor continua. Para copiar de um resultado, use `Ctrl+C`.
  / The browser's right-click menu (Back, Reload) no longer opens; text fields and the editor keep it. Use `Ctrl+C` to copy from a result.

## Como atualizar / Upgrading
A partir da 1.2.0, use **Ajuda → Verificar atualizações**. Em `deb`, `rpm` e Arch, instale o pacote do mesmo tipo por cima.
/ From 1.2.0, use **Help → Check for updates**. On `deb`, `rpm` and Arch, install the same package type over it.

# MamuteSQL 1.5.0

Backup e restauração sem instalar nada. / Backup and restore with nothing to install. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Backup e restauração** pelo botão direito no banco ou no schema (e em Ferramentas), em `.dump` ou `.sql`, com progresso na tela e cancelamento. `pg_dump`, `pg_restore` e `psql` 19 já vêm com o MamuteSQL.
  / **Backup and restore** from the database or schema right-click menu (and Tools), as `.dump` or `.sql`, with live output and cancel. `pg_dump`, `pg_restore` and `psql` 19 ship with MamuteSQL.

## Como atualizar / Upgrading
A partir da 1.2.0, use **Ajuda → Verificar atualizações**. Em `deb`, `rpm` e Arch, instale o pacote do mesmo tipo por cima. No Fedora 45 ou mais novo, o `rpm` instala também o `openssl3-libs`.
/ From 1.2.0, use **Help → Check for updates**. On `deb`, `rpm` and Arch, install the same package type over it. On Fedora 45 or newer, the `rpm` also pulls in `openssl3-libs`.

# MamuteSQL 1.4.0

Triggers na janela da tabela, acompanhamento da execução e menu do botão direito na busca. / Table triggers, run feedback and a right-click menu on search results. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Triggers na janela da tabela**: listar, ver, criar, editar, ativar, desativar e excluir, sempre mostrando o SQL antes. **Abrir DDL** e **Duplicar tabela** passam a incluí-los.
  / **Triggers in the table window**: list, view, create, edit, enable, disable and drop, always showing the SQL first. **Open DDL** and **Duplicate table** now include them.
- **Indicador de execução** com o tempo correndo, e **linhas afetadas** por UPDATE e DELETE no painel de resultados. Tempo e contagem passaram para uma barra no rodapé.
  / **Running indicator** with a live timer, and **affected rows** for UPDATE and DELETE in the results area. Time and count moved to a bar at the bottom.
- **Menu do botão direito** também nos resultados de busca; corrigido o menu que não abria em tabelas estrangeiras.
  / **Right-click menu** on search results too; fixed the menu not opening on foreign tables.

## Como atualizar / Upgrading
A partir da 1.2.0, use **Ajuda → Verificar atualizações**. Em `deb`, `rpm` e Arch, instale o pacote do mesmo tipo por cima.
/ From 1.2.0, use **Help → Check for updates**. On `deb`, `rpm` and Arch, install the same package type over it.

# MamuteSQL 1.3.0

Duplicar, renomear e excluir objetos pelo botão direito. / Duplicate, rename and drop objects from the right-click menu. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Duplicar, renomear e excluir qualquer objeto do schema** pelo botão direito na árvore (tabelas, views, funções, procedures, sequences, tabelas estrangeiras, domínios e tipos). O SQL aparece antes de executar; a exclusão mostra o que depende do objeto e, em produção, pede o nome.
  / **Duplicate, rename and drop any schema object** from the right-click menu in the tree. The SQL is shown before it runs; dropping lists what depends on the object and, on production, asks for its name.

## Como atualizar / Upgrading
Na 1.2.0, o próprio programa avisa (ou use **Ajuda → Verificar atualizações**). Em `deb`, `rpm` e Arch, e em versões anteriores à 1.2.0, instale o pacote do mesmo tipo por cima. Conexões, senhas e preferências são mantidas.
/ From 1.2.0 the app tells you (or use **Help → Check for updates**). On `deb`, `rpm` and Arch, and from versions before 1.2.0, install the same package type over it. Connections, passwords and preferences are kept.

# MamuteSQL 1.2.0

Inserir e excluir linhas na grade, aviso antes de perder alterações e atualização pelo próprio programa. / Insert and delete rows, a warning before losing changes, and updates from inside the app. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Atualização pelo próprio programa:** um aviso quando há versão nova (e **Ajuda → Verificar atualizações**); **Atualizar e reiniciar** baixa do GitHub, confere a assinatura e instala. A verificação ao abrir pode ser desligada. Em pacotes `deb`, `rpm` e Arch, o programa mostra o link.
  / **Updates from inside the app:** a notice when there is a newer version (and **Help → Check for updates**); **Update and restart** downloads from GitHub, verifies the signature and installs. The check on start can be turned off. `deb`, `rpm` and Arch packages get the link.
- **Inserir e excluir linhas na grade:** **Nova linha**, **Duplicar linha** e **Excluir linhas** (clique no número da linha para selecionar; Ctrl ou Shift para várias). Nada vai ao banco antes de **Salvar**, que mostra os comandos, roda tudo em uma transação só e não exclui uma linha alterada por outra pessoa.
  / **Insert and delete rows in the grid:** **New row**, **Duplicate row** and **Delete rows** (click a row number to select; Ctrl or Shift for more). Nothing reaches the database before **Save**, which shows the statements, runs them in one transaction and never deletes a row changed by someone else.
- **Aviso antes de perder alterações:** rodar de novo, filtrar, atualizar, fechar a aba ou o programa com alterações não salvas agora pergunta antes. O filtro e o botão Atualizar não ficam mais travados.
  / **Asks before losing changes:** rerun, filter, refresh, closing the tab or the app with unsaved changes now ask first. The filter and Refresh are no longer locked.

## Como atualizar da 1.1.0 / Upgrading from 1.1.0
Instale por cima uma última vez, com o pacote **do mesmo tipo que você já usa**; a partir da 1.2.0 o próprio programa avisa e se atualiza. Conexões, senhas e preferências são mantidas.
/ Install over it one last time with the **same package type you already use**; from 1.2.0 on the app tells you and updates itself. Connections, passwords and preferences are kept.

# MamuteSQL 1.1.0

Importar dados, editar células e abrir a tabela com duplo clique. / Import data, edit cells and open a table with a double click. Testado contra PostgreSQL 9.6 e 17.

## Novidades / New
- **Tela da tabela:** duplo clique numa tabela abre **Campos** (tipo, nulo, padrão, chave primária, comentário), **DDL** e **Dados** (até 1000 linhas pela chave primária, da maior para a menor; filtro na tabela inteira, exportação de todas as linhas filtradas e edição). O clique simples na tabela deixa de abrir o DDL na árvore.
  / **Table window:** double-click a table for **Fields**, **DDL** and **Data** (up to 1000 rows by primary key, newest first; filtering over the whole table, export and editing). A single click no longer opens the DDL in the tree.
- **Edição de células:** altere direto no resultado; nada vai ao banco antes de **Salvar**, que mostra os `UPDATE` e pede confirmação. Uma transação só, e nunca sobrescreve uma linha alterada por outra pessoa.
  / **Cell editing:** edit in the result grid; **Save** shows the `UPDATE`s and asks first. One transaction, and a row changed by someone else is never overwritten.
- **Importação de CSV e XLSX** para uma tabela existente: separador, aspas e codificação, mapeamento de colunas, prévia, cancelamento e carga tudo-ou-nada, com a linha do arquivo no erro.
  / **CSV and XLSX import** into an existing table: column mapping, preview, cancel, all-or-nothing, with the file line in errors.
- **Filtro nos resultados:** caixa de condição (como `id > 10 and nome = 'ana'`) e funil em cada coluna, aplicados no servidor sobre o resultado inteiro. Substitui a busca de texto.
  / **Result filtering:** condition box and per-column funnel, run on the server. Replaces the text search.
- **Pastas no menu lateral:** tabelas, views, funções e demais categorias abrem e fecham.
  / **Sidebar folders:** object categories expand and collapse.
- O botão **Exportar** passou para a barra dos resultados. / **Export** moved to the results bar.

## Correções / Fixes
- Schemas com funções sobrecarregadas voltam a mostrar os objetos no menu lateral e na busca. / Schemas with overloaded functions show their objects again.
- Cursor do editor visível no tema escuro. / Editor caret visible in the dark theme.

## Como atualizar da 1.0.0 / Upgrading from 1.0.0
Não precisa desinstalar. Feche o MamuteSQL, baixe o pacote **do mesmo tipo que você já usa** e instale por cima. As conexões, as senhas (no chaveiro do sistema) e as preferências ficam fora do programa e são mantidas; se quiser uma cópia de segurança, use antes **Arquivo → Transferir configurações… → Salvar em arquivo…** (o arquivo não leva senhas).
/ No need to uninstall. Close MamuteSQL, download the **same package type you already use** and install over it. Connections, passwords and preferences are kept.

- **Windows (`.exe`):** execute `MamuteSQL_1.1.0_x64-setup.exe` e escolha o mesmo modo de instalação de antes (só para você ou para todos).
- **Windows (`.msi`):** execute o `.msi` no mesmo idioma de antes. Não misture `.exe` e `.msi`; para trocar, desinstale a 1.0.0 primeiro.
- **Debian/Ubuntu:** `sudo apt install ./MamuteSQL_1.1.0_amd64.deb`
- **Fedora:** `sudo dnf install ./MamuteSQL-1.1.0-1.x86_64.rpm`
- **Arch Linux:** `sudo pacman -U mamutesql-1.1.0-1-x86_64.pkg.tar.zst`
- **AppImage:** substitua o arquivo antigo pelo novo e dê permissão de execução: `chmod +x MamuteSQL_1.1.0_amd64.AppImage`. Se um atalho aponta para o arquivo antigo, mantenha o mesmo nome ou ajuste o atalho.

Para conferir, veja a versão em **Ajuda → Sobre o MamuteSQL**. / Check the version in the About dialog.

## Downloads
- **Windows:** `MamuteSQL_1.1.0_x64-setup.exe` (instalador, português/inglês) ou `.msi`.
- **Debian/Ubuntu:** `.deb` (`sudo apt install ./MamuteSQL_1.1.0_amd64.deb`).
- **Fedora:** `.rpm` (`sudo dnf install ./MamuteSQL-1.1.0-1.x86_64.rpm`).
- **Arch Linux:** `.pkg.tar.zst` (`sudo pacman -U mamutesql-1.1.0-1-x86_64.pkg.tar.zst`).
- **Qualquer Linux / any Linux:** `.AppImage`.

## Limitações conhecidas / Known limitations
- Edições não salvas são descartadas sem aviso ao executar de novo, atualizar ou fechar a aba. / Unsaved cell edits are dropped without asking on rerun or tab close.
- Editar exige resultado de uma única tabela; colunas de chave e geradas não são editáveis; não há inclusão nem exclusão de linhas. / Editing needs a single-table result; no key or generated columns, no insert or delete.
- "Mais recentes" significa maior chave primária: com UUID aleatório a ordem não indica idade. / "Newest" means highest primary key.
- IA: sem provedores por API; no Windows ainda não verificada. / AI: no API providers; not verified on Windows.
- Sem DDL de foreign table; mensagens do backend só em inglês.
- Binários do Windows não são assinados: o SmartScreen pode avisar. / Windows binaries are unsigned: SmartScreen may warn.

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
