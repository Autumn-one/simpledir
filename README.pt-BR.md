<p align="center"><img src="crates/app/assets/brand/arke.svg" width="96" alt="Logotipo do simpledir"></p>

<h1 align="center">simpledir</h1>

<p align="center"><b>Um explorador de arquivos para Windows que nunca trava.</b><br>
Renderizado pela GPU, escrito em Rust, um único exe pequeno.</p>

<p align="center">
  <a href="https://github.com/Autumn-one/simpledir/releases"><img src="https://img.shields.io/github/v/release/Autumn-one/simpledir?label=download" alt="Última versão"></a>
  <a href="https://github.com/Autumn-one/simpledir/actions/workflows/ci.yml"><img src="https://github.com/Autumn-one/simpledir/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 e 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <b>Português (Brasil)</b></p>

<p align="center"><img src=".github/assets/preview.png" alt="simpledir exibindo uma pasta com o painel de visualização aberto"></p>

## Por que o simpledir

**Ele continua respondendo.** Listagem, ordenação, miniaturas, tamanhos de pasta, pesquisa e
operações com arquivos rodam fora da thread da interface. Um compartilhamento de rede inacessível
ou uma pasta com 100.000 arquivos não impede você de rolar, digitar ou trocar de guia.

**Ele encontra qualquer coisa, na hora.** O simpledir mantém um índice de nomes de arquivo dos seus
discos locais. Com o serviço opcional em segundo plano, ele lê diretamente a tabela mestra de
arquivos (MFT) do NTFS, indexando milhões de arquivos em segundos, e acompanha o journal de
alterações, de modo que o índice já está atualizado no instante em que você o abre.

**As operações com arquivos não fazem você esperar.** Uma pasta com 20.000 arquivos vai para a
Lixeira em 0,2 s, em vez de 47 s no Explorador de Arquivos, e é restaurada normalmente. Cópias e
movimentações mostram o progresso, entram em fila no mesmo disco, podem ser pausadas e podem ser
desfeitas.

**Foi feito para trabalhar em várias pastas ao mesmo tempo.** As guias ficam em uma barra lateral
vertical, podem ser fixadas e salvas como espaços de trabalho com nome. Qualquer guia se divide em
dois painéis que navegam em sincronia ou comparam seus conteúdos, e arrastar um arquivo para uma
guia, um favorito ou um segmento do caminho o solta ali mesmo.

**É seguro para o seu sistema.** O simpledir não tem telemetria. Fora o serviço de pesquisa opcional,
que o Windows registra quando você o instala, o simpledir só grava no registro se você ativar
"Abrir pastas no simpledir": nesse caso, ele se registra como o manipulador de pastas da sua conta do
Windows (somente em `HKEY_CURRENT_USER\Software\Classes`), e desativar a opção devolve tudo ao
estado anterior. As extensões de shell de outros programas rodam em um processo separado, então uma
extensão com defeito não derruba o simpledir.

Se o simpledir é útil para você, uma ⭐ no GitHub ajuda outras pessoas a encontrá-lo.

O simpledir foi destaque no [boletim semanal de tecnologia de Ruan Yifeng, edição 420](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html) e está listado no [awesome-rust](https://github.com/rust-unofficial/awesome-rust), no [awesome-gpui](https://github.com/zed-industries/awesome-gpui) e no AlternativeTo.

<p><a href="https://alternativeto.net/software/arke/about/?utm_source=badge&utm_medium=referral"><img src="https://alternativeto.net/static/badges/badge-compact-color.svg" alt="simpledir no AlternativeTo" height="40"></a></p>

## Recursos

<table>
  <tr>
    <td width="50%"><img src=".github/assets/split-view.png" alt="Uma guia dividida em dois painéis, detalhes à esquerda e ícones à direita"></td>
    <td width="50%"><img src=".github/assets/context-menu.png" alt="Menu de contexto do simpledir"></td>
  </tr>
  <tr>
    <td>Divida qualquer guia em dois painéis que navegam em sincronia ou comparam seus conteúdos.</td>
    <td>Um menu de contexto rápido próprio, com o menu completo do Windows a um clique de distância.</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/quick-look.png" alt="Visualização rápida exibindo um arquivo Markdown"></td>
    <td width="50%"><img src=".github/assets/properties.png" alt="Janela de Propriedades do simpledir para uma pasta"></td>
  </tr>
  <tr>
    <td>A visualização rápida (Espaço) mostra Markdown como o GitHub faz, além de imagens, PDF, arquivos do Office e código.</td>
    <td>Uma janela de Propriedades própria (Alt+Enter) que mostra para onde vai o espaço de uma pasta.</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/icons-light.png" alt="Exibição de ícones no tema claro"></td>
    <td width="50%"><img src=".github/assets/themes.png" alt="Configurações de tema e cor de destaque"></td>
  </tr>
  <tr>
    <td>Exibições de detalhes, ícones e colunas, com um painel de visualização para a maioria dos tipos de arquivo.</td>
    <td>Temas claro, escuro e cinza escuro, cores de destaque e um matiz ou imagem de fundo.</td>
  </tr>
</table>

**Navegar**
- Exibições de detalhes, ícones (qualquer tamanho até 256 px, Ctrl+roda do mouse) e colunas. Em
  Detalhes, as pastas podem ser expandidas no próprio lugar, e você pode ordenar por várias colunas,
  reordenar colunas e mostrar os destinos de atalhos. Os itens podem ser agrupados, e um clique no
  título de um grupo o recolhe.
- Cada pasta lembra a sua exibição e a sua ordenação.
- Guias que você pode fixar ou salvar como espaços de trabalho. Divida uma guia em dois painéis com
  uma única visualização compartilhada, navegação sincronizada e comparação de pastas. Clique com o
  botão do meio ou Ctrl+clique em uma pasta na barra lateral, em Início ou na barra de endereços
  para abri-la em uma nova guia (Ctrl+clique duplo na lista de arquivos).
- A caixa de pesquisa fica no meio da barra de título e pesquisa no painel ativo. Cada painel tem
  sua própria linha com Acima, o caminho e os botões de exibição, então na exibição dividida cada
  lado mantém o seu próprio filtro.
- Arraste uma guia para fora para dar a ela uma janela própria, ou solte arquivos em uma guia para
  copiá-los ou movê-los para a pasta dela.
- Favoritos no topo da barra lateral e em Início, como blocos e como lista: adicione uma pasta ou
  uma guia pelo menu dela, ou arraste-a até lá. Arraste-os para reordenar (os outros abrem espaço,
  como os ícones de aplicativos em um celular) ou para fora para removê-los, e renomeie-os sem
  renomear a pasta. As pastas fixadas em Acesso rápido no Explorador de Arquivos também aparecem.
- Uma janela por padrão (desde a 0.7): pastas de outros aplicativos, Win+E e iniciar o simpledir de novo
  adicionam uma guia à última janela usada. Desative "Janela única" nas configurações para ter uma
  janela para cada um.
- Com "Novas janelas abrem em: Últimas guias", as janelas abertas quando você encerra o simpledir (ou o
  Windows é desligado) voltam com as suas guias. Uma janela que você fecha enquanto outras
  continuam abertas não é mantida.
- Pastas que se abrem ao arrastar sobre elas, uma prateleira para reunir arquivos de pastas
  diferentes e uma página Início com seus favoritos, arquivos recentes, unidades e locais de rede,
  cada um com o seu próprio menu de contexto (as unidades têm Ejetar, Formatar, Limpeza de Disco e
  Propriedades).
- Deslize com dois dedos no touchpad para voltar e avançar, como em um navegador.
- A barra lateral pode ser alargada arrastando a borda e se recolhe em uma coluna de ícones
  (Ctrl+B), que pode ser configurada para abrir sobre o conteúdo quando você pausa o ponteiro
  sobre ela (desativado por padrão). Favoritos, Este Computador e Rede se recolhem separadamente
  com um clique no título, Início, Favoritos e Este Computador podem ser ocultados, e a árvore de
  pastas acompanha a pasta em que você está. As colunas da exibição de colunas podem ser
  redimensionadas. O › antes da unidade na barra de caminho leva a Início, Documentos, qualquer
  unidade ou um compartilhamento de rede que você abriu.
- Escala da interface de 80% a 150%, somada à escala do próprio Windows.
- Paleta de comandos (Ctrl+Shift+P) para todos os comandos, e atalhos que você pode alterar.

**Visualização**
- Um painel de visualização redimensionável e a visualização rápida (Espaço) para imagens (SVG
  também), PDF, Word, Excel e PowerPoint, texto e código com realce de sintaxe, Markdown, arquivos
  compactados, arquivos `.gz` e pastas.
- Vídeos mostram um quadro e PDFs mostram a primeira página como miniatura. A visualização rápida
  amplia texto, documentos e páginas de PDF (Ctrl+roda), e o Espaço pode passar o item a outro
  programa de visualização, como o QuickLook.

**Pesquisa**
- Enquanto você digita, nesta pasta, nas subpastas ou em todo o computador, com correspondência
  aproximada e filtros de tipo, tamanho e data ([sintaxe de pesquisa](#sintaxe-de-pesquisa)).
- Pesquisa dentro de arquivos, incluindo PDF e documentos do Office, em uma pasta e suas subpastas.
- Arquivos e pastas que você abre com frequência vêm primeiro nos resultados de todo o computador.

**Arquivos**
- Copiar e mover pelo mecanismo do shell do Windows, com progresso, desfazer e refazer. Tarefas no
  mesmo disco entram em fila e podem ser pausadas, com verificação opcional após a cópia ou
  delegação a outro programa de cópia, como o TeraCopy (experimental). Muitos arquivos pequenos entre SSDs locais são copiados
  vários de uma vez, bem mais rápido que um por um.
- Renomear em lote, "Mover para nova pasta" e um menu de mover/copiar/atalho quando você arrasta com
  o botão direito do mouse ou solta com Alt pressionado.
- Uma janela de Propriedades própria (Alt+Enter): tamanhos, para onde vai o espaço de uma pasta,
  atributos, o aplicativo com que um arquivo abre, SHA-256 e desbloqueio de arquivos baixados. A do
  próprio Windows está a um clique de distância. Um disco inteiro é contabilizado em segundos, a
  partir do índice de pesquisa ou, com o serviço de pesquisa, da tabela de arquivos do disco, como
  o WizTree faz.

**Locais**
- Compartilhamentos de rede que falham rápido quando um servidor está offline e mostram o último
  conteúdo conhecido; `\\server` lista os seus compartilhamentos. Locais SFTP e WebDAV
  (experimental; http simples somente depois que você permitir para aquele local). Unidades
  mapeadas e locais de rede podem ter nomes próprios, guardados apenas no simpledir.
- OneDrive e outras pastas na nuvem com status de sincronização. As visualizações nunca baixam
  arquivos que existem apenas online.
- Celulares e outros dispositivos conectados por USB aparecem em Este Computador: navegue por eles,
  abra arquivos e copie-os para o PC (por enquanto só leitura, então nada muda no dispositivo).
- Arquivos compactados: visualize e extraia zip e 7z (também com senha), tar (.gz, .xz, .bz2, .zst) e RAR, compacte em
  zip. RAR e os tars xz / bzip2 / zstd usam a libarchive incluída no Windows (melhor no Windows 11
  23H2 e posterior).

**Windows**
- Pastas grandes vão para a Lixeira de uma só vez em unidades locais: 20.000 arquivos em cerca de
  um quarto de segundo, em vez de 40 s, já que o Windows não verifica cada arquivo antes. Restaurar
  funciona normalmente, e tudo o que ele não pode garantir (unidades de rede, OneDrive, arquivos em
  uso, políticas) fica a cargo do Windows. Pode ser desativado nas configurações. Arquivos soltos
  levam alguns milissegundos cada, ainda de duas a seis vezes mais rápido que o Windows. Quando a
  Lixeira está cheia, os itens mais antigos abrem espaço, como no Explorador de Arquivos, sem deixar a
  exclusão mais lenta.
- As atualizações são baixadas em silêncio em segundo plano e instaladas na próxima vez que o simpledir
  reiniciar, nunca enquanto arquivos estão sendo copiados e nunca em uma conexão limitada.
- Os menus abrem em janelas próprias, como os menus do Windows, então perto da borda eles passam
  além da janela do simpledir em vez de ficarem espremidos. Os comandos do Windows que você fixa em
  "Mostrar mais opções" (Git Bash, Windows Terminal, VS Code, 7-Zip, NanaZip...) aparecem assim
  que o menu abre, e Shift+clique com o botão direito adiciona os estendidos, como no Explorador de
  Arquivos.
- Lançadores e scripts (Listary, ALTRun, AutoHotkey, PowerShell) podem ler as janelas, guias e
  seleção do simpledir e abrir pastas por meio de uma única interface JSON ([docs/integration.md](docs/integration.md)).
- Silencioso quando ocioso: nada mudando na tela significa nada redesenhado, inclusive minimizado.
  Tamanhos de pasta, indexação e o serviço de pesquisa rodam com baixa prioridade no modo de
  eficiência do Windows, e com apenas o ícone da bandeja restante o simpledir libera seus caches.
- Opcionalmente (experimental), abrir pastas no simpledir em vez do Explorador de Arquivos (inclusive
  pastas abertas por outros aplicativos), também "Mostrar na pasta" de navegadores e "Abrir local do
  arquivo" de outros aplicativos. Ele registra o simpledir como o manipulador de pastas da sua conta e é
  desfeito quando você desativa a opção. O Explorador de Arquivos que você inicia por conta própria
  (Win+E, a barra de tarefas, o menu Iniciar) continua sendo o Explorador de Arquivos, a menos que
  você também ative "Win+E e o ícone do Explorador de Arquivos também abrem o simpledir".
- Suporte a leitores de tela, versões x64 e ARM64 (ambas testadas em hardware real), lista de
  atalhos da barra de tarefas, ejeção segura de USB, bandeja do sistema, backup das configurações.
  Inglês, chinês simplificado e tradicional, japonês, alemão, espanhol e português do Brasil
  (correções no texto são bem-vindas nas issues).

Os recursos *experimentais* são cobertos por testes automatizados e servidores de teste locais, mas
ainda não são amplamente usados; veja o [changelog](CHANGELOG.md). Comentários nas issues são
bem-vindos.

## Desempenho

<p align="center"><img src=".github/assets/responsive.gif" alt="simpledir abrindo uma pasta com 100.000 arquivos, rolando, reordenando e filtrando ao mesmo tempo, e depois informando um servidor offline em menos de um segundo enquanto a navegação continua (tempo real)"></p>

<p align="center"><img src=".github/assets/search-compare.gif" alt="Pesquisando um arquivo em todo o C: no Explorador de Arquivos, no Files e no simpledir (velocidade 3×; o cronômetro mostra segundos reais)"></p>

<p align="center"><img src=".github/assets/delete-compare.gif" alt="Enviando a mesma pasta de 20.000 arquivos (2,48 GB) para a Lixeira: simpledir em 0,2 s, Explorador de Arquivos em 47,3 s, e depois restaurando-a da Lixeira (velocidade 5×; os cronômetros mostram segundos reais)"></p>

| | simpledir | Para comparação |
| --- | --- | --- |
| Montar do zero o índice do disco inteiro (cerca de 4 milhões de arquivos) | cerca de 10 s, cerca de 130 MB de memória depois | Everything 1.4.1: 21 s, cerca de 400 MB |
| Encontrar um arquivo em qualquer lugar do C: | os resultados aparecem enquanto você digita | Files 4.3: cerca de 26 s · Explorador de Arquivos: nenhum resultado após 30 s* |
| Abrir uma pasta com 100.000 arquivos | cerca de 0,7 s, 128 MB | File Pilot 0.8.5: 1,0–1,4 s, 563 MB · Explorador de Arquivos: 2–3 s |
| Enviar 20.000 arquivos (2,48 GB) para a Lixeira | 0,2 s | Explorador de Arquivos: 47,3 s |

\* O arquivo estava fora das pastas que o Windows Search indexa. Dentro delas, o Explorador de
Arquivos encontra arquivos muito mais rápido.

<details>
<summary>Como isso foi medido</summary>

Um PC: Intel i9-13900, 64 GB de RAM, Samsung 990 PRO NVMe, Windows 11 (build 26200), com
antivírus em tempo real ativado, o que deixa todos os programas mais lentos. Os caches do sistema
de arquivos estavam aquecidos.

- **Índice**: o serviço de pesquisa do simpledir lendo a tabela mestra de arquivos do NTFS, em um perfil
  novo; Everything 1.4.1 Lite com o seu serviço, com tamanho do arquivo e data de modificação
  indexados (os padrões), depois de apagar o seu banco de dados. Os números do simpledir vêm de
  `simpledir --bench index`, os do Everything do seu log de depuração; a memória é o working set após o
  fim da indexação.
- **Pesquisa**: cada programa iniciado em `C:\` e pesquisando o mesmo nome de arquivo; o cronômetro
  começa quando a digitação começa. O Explorador de Arquivos e o Files dependem do Windows Search
  para as pastas indexadas e varrem o disco nos demais lugares.
- **Pasta**: uma pasta com 100.000 arquivos gerados (`cargo run -p genfiles -- 100000`), aberta a
  partir de uma inicialização a frio de cada programa; mediana de três execuções após um
  aquecimento, cronometrada até a janela parar de mudar. O File Pilot (beta gratuito) só aparece
  neste teste: ele ainda não tem pesquisa em todo o disco.
- **Lixeira**: a mesma pasta (20.000 arquivos em 20 pastas, 2,48 GB) enviada para a Lixeira de cada
  programa em uma única tomada, cronometrada de Excluir até a pasta sair da lista. O simpledir usa sua
  Lixeira rápida (ativada por padrão para unidades locais); ambos restauram a partir da Lixeira do
  Windows normalmente.

Os seus números serão diferentes. O simpledir registra seus próprios tempos em `%LOCALAPPDATA%\simpledir\simpledir.log`.

Execute `simpledir --bench index` para medir o índice no seu computador.

</details>

## Instalação

Baixe em [Releases](https://github.com/Autumn-one/simpledir/releases). Os dois downloads são o mesmo
simpledir, com os mesmos recursos e atualizações, e ambos guardam as configurações em `%APPDATA%\simpledir`:

- **Portátil**, `simpledir-<version>.exe`: um único exe, sem runtime, que roda de qualquer pasta. Nada é
  instalado, então ele não aparece no menu Iniciar nem em Configurações › Aplicativos;
  Configurações › Sobre › **Remover o simpledir deste computador** o remove.
- **Instalador**, `simpledir-<version>-setup.exe`: instala o simpledir para a sua conta sem aprovação de
  administrador, ou para todos os usuários em Arquivos de Programas, e o adiciona ao menu Iniciar e
  a Configurações › Aplicativos, onde você pode desinstalá-lo.

Em PCs ARM64, use os arquivos `-arm64` (`simpledir-<version>-arm64.exe`,
`simpledir-<version>-arm64-setup.exe`).

As versões ainda não têm assinatura de código, então o SmartScreen pode pedir confirmação na
primeira vez. A assinatura pela SignPath Foundation está em andamento, veja a
[política de assinatura de código](#política-de-assinatura-de-código).

O simpledir consulta o GitHub por uma nova versão cerca de uma vez por hora e só instala uma quando você
mandar (Configurações › Sobre).

<details>
<summary><b>Serviço opcional em segundo plano</b></summary>

Configurações › Pesquisa › Atualizações em tempo real instala um pequeno serviço do Windows, com
aprovação de administrador. Ele lê apenas o journal de alterações e a tabela mestra de arquivos do
sistema de arquivos, nunca o conteúdo dos arquivos, e nunca informa nomes dentro das pastas de
perfil de outros usuários. Você pode removê-lo no mesmo lugar.

</details>

## Sintaxe de pesquisa

Digite na caixa de pesquisa (Ctrl+F). O painel abaixo dela escolhe o escopo (esta pasta, subpastas
ou todo o computador) e os filtros; Tab move o foco para ele. Esta pasta é filtrada de forma
aproximada, então `rprt` encontra `report`. Subpastas e todo o computador listam os nomes que contêm as
palavras como foram digitadas; os que só têm as letras na ordem ficam em "Resultados semelhantes" até
que seja aberto, e aparecem na hora quando nada corresponde exatamente. Comece com `'` (`'report`) para
ver só correspondências exatas. Os filtros também podem ser digitados e combinados:

| Filtro | Exemplo | Significado |
| --- | --- | --- |
| `type:` | `type:image;video`, `type:folder` | Tipo de arquivo: folder, document, image, audio, video, archive, code, app |
| `ext:` ou `*.` | `ext:pdf;docx`, `*.png` | Extensão do arquivo |
| `size:` | `size:>10mb`, `size:1mb..10mb`, `size:large` | Tamanho do arquivo (`empty`, `tiny`, `small`, `medium`, `large`, `huge`, `gigantic`, como no Everything) |
| `dm:` | `dm:today`, `dm:7d`, `dm:2026-11`, `dm:>2026-01-01` | Data de modificação: uma palavra-chave, as últimas N horas/dias/semanas ou um intervalo de datas |
| `file:` / `folder:` | `folder: photos` | Somente arquivos ou somente pastas |
| `folder\name` | `docs\report` | Nome dentro de uma pasta cujo nome corresponde a `docs` |
| `content:` | `content:"due date"` | Texto dentro de arquivos, incluindo PDF e documentos do Office (esta pasta e subpastas) |

Com filtros mas sem nome (`ext:pdf dm:7d`), os resultados são listados do mais novo para o mais
antigo. As palavras-chave de data também funcionam no idioma da interface (今天, 本周, 本週…). Em
todo o computador, o que você abre com frequência fica mais bem posicionado; desative isso ou
limpe em Configurações › Pesquisa.

## Teclado

<details>
<summary>Atalhos</summary>

| Teclas | Ação |
| --- | --- |
| Ctrl+T | Ir para uma pasta (locais recentes, guias abertas e caminhos) |
| Ctrl+Shift+P | Paleta de comandos: pesquise qualquer comando e execute-o; todos os atalhos podem ser alterados em Configurações › Atalhos de teclado |
| Ctrl+N | Nova janela na pasta atual |
| Ctrl+W · Ctrl+Shift+T | Fechar guia (na exibição dividida, o lado ativo) · reabrir a guia fechada |
| Ctrl+Tab · Ctrl+Shift+Tab · Ctrl+1…9 | Alternar entre guias |
| Ctrl+Shift+S · Ctrl+Shift+D | Painel duplo: navegação sincronizada · comparar pastas |
| Tab · Alt+C · Alt+M | Exibição dividida: alternar entre painéis · copiar · mover a seleção para o outro painel |
| Ctrl+F · Ctrl+Shift+F · Ctrl+K | Pesquisar nesta pasta · nesta pasta e subpastas · em todo o computador; Tab move o foco para o escopo e os filtros |
| Ctrl+L · Alt+D | Editar o caminho |
| F6 · Shift+F6 | Próxima · anterior área: lista de arquivos, barra lateral, barra de caminho, barra de ferramentas, caixa de pesquisa |
| Alt+← · Alt+→ · Alt+↑ | Voltar · avançar · acima |
| F5 · Ctrl+R | Atualizar |
| Espaço | Visualização rápida |
| F2 | Renomear (vários selecionados: renomeia todos) |
| Shift+F10 | Menu de contexto |
| Ctrl+Shift+N | Nova pasta |
| Ctrl+C · Ctrl+X · Ctrl+V | Copiar · recortar · colar, compartilhado com o Explorador de Arquivos |
| Ctrl+Shift+C | Copiar caminho |
| Ctrl+Z · Ctrl+Y ou Ctrl+Shift+Z | Desfazer · refazer a última operação com arquivos |
| Ctrl+Shift+A | Adicionar à prateleira |
| Delete · Shift+Delete | Mover para a Lixeira · excluir permanentemente |
| Ctrl+H | Mostrar itens ocultos |
| Ctrl+Shift+1…4 · Ctrl+Shift+6 | Ícones, de extragrandes a pequenos · exibição de detalhes |
| Ctrl+, | Configurações |

</details>

## Acessibilidade

O simpledir funciona com os leitores de tela do Windows por meio do UI Automation, a interface usada pelo
Narrator e pelo NVDA; o JAWS também deve funcionar. Foi verificado com o NVDA e com ferramentas de UI
Automation. Retornos de pessoas que usam leitor de tela no dia a dia são muito bem-vindos, também
sobre outros leitores de tela.

Funciona pelo teclado e com leitor de tela: a lista de arquivos, a barra lateral, as guias, a barra
de caminho, a barra de ferramentas, a pesquisa, as Configurações, os menus e a janela de
Propriedades. F6 e Shift+F6 passam de uma área para outra. Alguns diálogos ainda não foram verificados.

O [guia de teclado](docs/keyboard.md) (em inglês) lista todos os atalhos por área. Se algo não puder
ser alcançado ou não for anunciado, [abra uma issue](https://github.com/Autumn-one/simpledir/issues) e
informe seu leitor de tela e a versão.

## Perguntas frequentes

<details>
<summary><b>A AGPL me afeta se eu apenas usar o simpledir, em casa ou no trabalho?</b></summary>

Não. A licença só acrescenta obrigações quando você distribui um simpledir modificado (ou o oferece por
uma rede); usá-lo, inclusive dentro de uma empresa, não traz nenhuma.

</details>

<details>
<summary><b>O que ele altera no meu sistema?</b></summary>

Nada, a menos que você peça. Instalar o serviço de pesquisa opcional (com a sua aprovação) o
registra no Windows, que mantém os serviços em
`HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\simpledirIndex`. Fora isso, a única alteração no
registro é a configuração opcional "Abrir pastas no simpledir", que registra o simpledir como o manipulador de pastas da sua conta do Windows, somente em
`HKEY_CURRENT_USER\Software\Classes`: os verbos `open` e `explore` de `Folder` (de modo que toda
pasta que o shell abre, inclusive "Mostrar na pasta" de navegadores e editores, inicia o simpledir em
vez do Explorador de Arquivos; o que o simpledir não consegue mostrar, como o Painel de Controle, é
repassado direto ao Explorer) e, somente com "Win+E e o ícone do Explorador de Arquivos também
abrem o simpledir", o manipulador de Win+E. O que existia antes é salvo em
`%APPDATA%\simpledir\folder-handler-backup.json` e restaurado exatamente quando você desativa a
configuração ou executa `simpledir --restore-explorer`. O simpledir também continua observando novas janelas
do Explorer para os casos que o registro não alcança, como `explorer.exe /select,...`. Em PCs em
que o Windows envia Win+E direto ao Explorador de Arquivos sem consultar o registro (uma mudança
que o Windows vem implantando desde o fim de 2026), o simpledir assume o Win+E com um hook de teclado
enquanto roda em segundo plano: ele só reage ao E enquanto uma tecla Windows está pressionada e não
grava nada. As configurações ficam em `%APPDATA%\simpledir`, o índice de pesquisa, o log e as
atualizações baixadas em `%LOCALAPPDATA%\simpledir`. "Iniciar quando eu entrar no Windows" é um atalho na
sua pasta Inicializar, e "Mostrar o simpledir no menu Iniciar" um na sua pasta do menu Iniciar. As senhas
de locais SFTP e WebDAV vão para o Gerenciador de Credenciais do Windows, e somente quando você
marca "Lembrar". O serviço de pesquisa opcional é a única parte que precisa de aprovação de
administrador. O instalador, se você o usar, adiciona a entrada de desinstalação que o Windows lista
em Configurações › Aplicativos (para a sua conta, ou para todos os usuários quando instalado ali) e
pede aprovação apenas para uma instalação para todos os usuários.

</details>

<details>
<summary><b>Como removo tudo completamente?</b></summary>

Configurações › Sobre › **Remover o simpledir deste computador**. Ele remove o serviço de pesquisa se
você o instalou (o Windows pede aprovação de administrador para essa parte), os atalhos do menu
Iniciar e de "Iniciar quando eu entrar no Windows", as senhas SFTP e WebDAV salvas, a lista de
atalhos, `%LOCALAPPDATA%\simpledir`, `%APPDATA%\simpledir` (a menos que você marque "Manter minhas
configurações") e, por fim, o próprio exe, e então mostra o que removeu.

Em um terminal ou script: `simpledir --uninstall`, com `--keep-settings`, `--quiet` (sem diálogos,
apenas o pedido de administrador para o serviço) ou `--dry-run` (apenas lista o que removeria).
Instalou com Scoop ou winget (quando o simpledir estiver disponível no winget)? `simpledir --uninstall` deixa o exe para o gerenciador de pacotes; remova-o
com `scoop uninstall simpledir` ou `winget uninstall Autumn-one.simpledir`.

Ele também desativa "Abrir pastas no simpledir" e restaura o manipulador de pastas anterior. Vai remover o simpledir manualmente? Desative essa configuração (ou execute `simpledir --restore-explorer`) **antes** de apagar o exe, para que as pastas continuem abrindo no Explorador de Arquivos.

</details>

<details>
<summary><b>Por que o SmartScreen ou meu antivírus emite um aviso?</b></summary>

As versões ainda não têm assinatura de código, e um exe novo sem assinatura não tem reputação no
SmartScreen. Cada versão traz nas suas notas uma soma de verificação SHA-256 e uma análise do
VirusTotal dos exes, e você sempre pode compilá-lo a partir do código-fonte por conta própria. Para
versões posteriores à 0.1.0,
`gh attestation verify simpledir-<version>.exe -R Autumn-one/simpledir` confirma que um exe foi compilado pelo fluxo de trabalho de versões deste repositório.

Alguns antivírus bloqueiam cada nova versão até que você a permita. Se ele impedir a nova versão
quando o simpledir reiniciar após uma atualização, o simpledir restaura a versão que você tinha e avisa;
permita o `simpledir.exe` no seu antivírus e atualize de novo.

</details>

<details>
<summary><b>Haverá uma versão para Linux ou macOS?</b></summary>

Ainda não. O `crates/core` é em grande parte independente de plataforma, mas as partes que tornam o
simpledir rápido no Windows (o índice MFT, a integração com o shell) são específicas do Windows. Conte
em uma issue o que você precisaria.

</details>

## O que o simpledir não vai fazer

Alguns pedidos aparecem de novo e de novo, e a resposta para eles já está definida. Aqui está o que o
simpledir não vai fazer, por quê, e o que usar no lugar, para que você não precise abrir uma issue e
esperar pela mesma resposta. Issues que pedem essas coisas são fechadas com um link para esta seção.

### Plugins ou extensões que rodam dentro do simpledir

O simpledir substitui um programa que você abre centenas de vezes por dia. Quando um código dentro dele se
comporta mal, trava ou fecha, é o simpledir que parece quebrado, e não dá para saber de quem era o código.
Uma API de plugins também teria de continuar compatível por anos e, com um único mantenedor,
atrasaria cada mudança no próprio código do simpledir. É por isso que até as extensões do menu de contexto
que o próprio Windows carrega rodam em um processo separado, nunca no simpledir. Uma sandbox não muda
isso: os comandos, painéis e configurações de um plugin continuariam nos menus, na barra lateral e
nas operações de arquivo do simpledir.

**No lugar:** outros programas trabalham com o simpledir por fora, pela
[API de integração](docs/integration.md) (ler o que o simpledir mostra, abrir uma pasta, executar um
comando), do jeito que launchers e scripts trabalham com o Everything. Está previsto: uma pesquisa
somente leitura no índice do simpledir, notificações quando a pasta ou a seleção muda, e comandos
personalizados que executam um programa à sua escolha nos arquivos selecionados pelo menu de contexto
ou pela barra de ferramentas. Perto da versão 1.0 também haverá um lugar que reúne as ferramentas da
comunidade feitas com ela.

### Colocar código em outros programas

O simpledir não injeta código em outros processos e não substitui componentes do próprio Windows. Por
isso ele não vai substituir as caixas de diálogo Abrir e Salvar de outros apps: essas caixas rodam
dentro de cada app, e o Windows não tem uma forma suportada de trocá-las por outro programa. Toda
ferramenta que faz isso registra a própria DLL no lugar da do sistema, e softwares de segurança
tratam isso como sequestro.

### Rodar como administrador por conta própria

O simpledir não se eleva sozinho: ele roda com permissões normais e, mesmo quando algo o inicia como
administrador, ele reinicia com permissões normais. Um programa rodando como administrador, e cada
extensão do shell que ele carrega, pode mudar qualquer coisa no seu PC, e um gerenciador de arquivos
fica aberto o dia todo. Quando uma operação precisa de permissões de administrador (colar em
Program Files, por exemplo), o simpledir pede ao Windows (UAC) só para essa operação, e ela roda fora do
simpledir.

### Suporte especial para um único programa

O simpledir não tem código escrito para um app, launcher ou cliente de sincronização específico. Toda
ferramenta recebe a mesma API de integração e os mesmos mecanismos do Windows, então a atualização de
uma ferramenta não consegue quebrar o simpledir, e todas são tratadas da mesma forma.

### Acesso à rede que você não pediu

O simpledir se conecta só aos lugares que você adiciona (compartilhamentos de rede, SFTP, WebDAV) e ao
GitHub para verificar atualizações, o que você pode desligar (veja [Privacidade](#privacidade)).
Downloads são conferidos pela assinatura. Não há telemetria, e tudo o que enviaria dados para um
serviço de terceiros fica desligado até você ligar.

### Um navegador web

Nenhum navegador embutido: nada de páginas web na barra de endereço, nem visualizações de HTML que
executam a página. Um motor de navegador acrescentaria muito tamanho, memória e superfície de ataque
a cada janela do simpledir.

### Uma configuração para cada preferência

Configurações entram quando os hábitos das pessoas se dividem claramente e não há outro jeito, não
para transformar cada detalhe em opção. Como eu avalio sugestões de interface e design está em
[About UI and design suggestions](https://github.com/Koimsurai/Arke/discussions/620).

### Qualquer coisa que deixe o simpledir mais lento

Velocidade é a razão de o simpledir existir. Um recurso que custa tempo em cada pasta, cada clique direito
ou cada inicialização não entra, nem mesmo atrás de uma configuração. O trabalho que pode esperar roda
em segundo plano.

### Pull requests (por enquanto)

O simpledir ainda não aceita pull requests (veja [CONTRIBUTING](CONTRIBUTING.md)); pretendo abri-los perto
da versão 1.0. Até lá, ajuda mais uma issue que descreva o problema, ou que diga em que parte do
código você encontrou a causa.

## Relatar um problema

O jeito mais fácil é pelo simpledir: **Configurações › Sobre › Relatar um problema › Abrir uma issue no GitHub**.
Ele preenche as versões do simpledir e do Windows, as principais configurações e as últimas linhas do
log, com os nomes de conta, computador, servidor e arquivos removidos. Você também pode copiar o
relatório ou salvá-lo como arquivo e enviá-lo de outra forma, e **Mostrar arquivo de log** abre o
próprio log.

Se o simpledir não iniciar, o log está em `%LOCALAPPDATA%\simpledir\simpledir.log`.

## Compilar a partir do código-fonte

Você precisa do Windows 10 ou 11, das ferramentas de build do MSVC e do rustup; a versão da
toolchain é fixada em `rust-toolchain.toml` e instalada automaticamente.

```bash
cargo simpledir                     # run
cargo simpledir -- "C:\Windows"     # open a folder
cargo nextest run --workspace  # tests
cargo lint                     # clippy, as strict as CI
```

| Caminho | |
| --- | --- |
| `crates/core` | Modelo independente de plataforma: listagem, ordenação, filtragem, pesquisa, índice |
| `crates/formats` | Formatos de arquivo para a pré-visualização e a busca no conteúdo: Office, Markdown, EXIF, codificações de texto, realce de sintaxe |
| `crates/app` | O aplicativo GPUI e o código do Windows que depende dele |
| `crates/platform` | A camada do sistema operacional, sem o aplicativo: operações com arquivos, os menus do shell, unidades, a Lixeira (por enquanto só Windows) |
| `crates/ui` | O sistema de design e os controles GPUI: tema, ícones, animações, campo de texto, pop-ups |
| `crates/indexd` | O serviço opcional em segundo plano (MFT e journal USN) |
| `crates/notes` | Notas da versão: o formato dos changesets e os changelogs (a página Novidades e o xtask) |
| `tools/xtask` | Ferramentas de lançamento: changesets, versionamento, empacotamento, publicação |

Por enquanto, o simpledir não aceita pull requests, mas relatos de bugs e ideias são muito bem-vindos
como [issues](https://github.com/Autumn-one/simpledir/issues). Veja [CONTRIBUTING.md](CONTRIBUTING.md)
para as convenções e o processo de lançamento.

## Agradecimentos

O simpledir é construído sobre o [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), o
framework de interface do editor Zed, e sobre os crates de código aberto listados em
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md). A sintaxe de pesquisa segue o
[Everything](https://www.voidtools.com/), o visual deve muito ao aplicativo
[Files](https://files.community/), e a barra lateral de guias é uma homenagem ao navegador Arc.

Obrigado à comunidade [LINUX DO](https://linux.do).

O nome vem da mitologia grega: simpledir é a irmã gêmea de Íris, ambas mensageiras aladas.

## Política de assinatura de código

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/) (assinatura de código gratuita da SignPath.io, certificado
emitido pela SignPath Foundation).

- Commits e revisão: [Koimsurai](https://github.com/Koimsurai)
- Aprovação: [Koimsurai](https://github.com/Koimsurai)

Só são assinados os exe que o fluxo de publicação deste repositório no GitHub Actions compila a
partir de um commit com tag, e cada versão é aprovada manualmente antes de ser assinada.

## Privacidade

O simpledir não coleta nem envia nenhum dado sobre você ou seus arquivos. Ele só se conecta à internet
para consultar o GitHub por uma nova versão (cerca de uma vez por hora, pode ser desativado em
Configurações › Sobre), para baixar uma quando você escolhe instalá-la e para acessar os
compartilhamentos de rede e os locais SFTP e WebDAV que você mesmo abre.

Se o GitHub estiver lento ou bloqueado onde você está, Configurações › Sobre › Atualizações › Rota de
download envia a busca e o download de atualizações por um espelho (um endereço `https://` colocado antes
do endereço do GitHub) ou um proxy HTTP (`host:porta`) que você escolher. O simpledir não inclui nenhum e só
usa um se você digitar. Quem o opera vê seu endereço IP e qual versão do simpledir você consulta ou baixa;
nada mais passa por ele. Se falhar, o simpledir consulta o GitHub diretamente e mostra isso abaixo da
configuração. O simpledir só instala downloads assinados com a própria chave, então um espelho ou proxy não
consegue empurrar uma versão alterada ou mais antiga.

## Licença

[AGPL-3.0](LICENSE). Os avisos de terceiros estão em [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), e
os textos completos das licenças das dependências incluídas no exe em
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) (também em Configurações › Sobre › Licenças).
