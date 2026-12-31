<!-- markdownlint-configure-file {
  "MD013": {
    "code_blocks": false,
    "tables": false
  },
  "MD033": false,
  "MD041": false
} -->

<div align="center">

<sup>特别鸣谢：</sup>

<table>
  <tr>
    <td align="center">
      <!-- markdownlint-disable-next-line MD013 -->
      <a href="https://go.warp.dev/zoxide"><img alt="Sponsored by Warp" width="230" src="https://raw.githubusercontent.com/warpdotdev/brand-assets/refs/heads/main/Github/Sponsor/Warp-Github-LG-03.png" /></a>
      <div><sup><b>Warp，为多 AI 智能体协作编码而生。</b></sup></div>
      <div><sup>适用于 macOS、Linux 和 Windows。</sup></div>
      <div><sup>
        访问
        <a href="https://go.warp.dev/zoxide"><u>warp.dev</u></a>
        了解更多。
      </sup></div>
    </td>
    <td align="center">
      <!-- markdownlint-disable-next-line MD013 -->
      <a href="https://www.recall.ai/careers?ashby_jid=7b02811e-bc91-4ef2-925d-f56a5acac13b&utm_source=github&utm_medium=sponsorship&utm_campaign=zoxide"><img alt="Sponsored by Recall.ai" width="230" src="https://github.com/user-attachments/assets/0c5cb177-561c-4637-bef6-cf584939c829" /></a>
      <div><sup>峰值负载下每秒处理超过 3TB 视频，</sup></div>
      <!-- markdownlint-disable-next-line MD013 -->
      <div><sup>现<a href="https://www.recall.ai/careers?ashby_jid=7b02811e-bc91-4ef2-925d-f56a5acac13b&utm_source=github&utm_medium=sponsorship&utm_campaign=zoxide">于旧金山招聘。</a></sup></div>
    </td>
  </tr>
</table>

<hr />

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./contrib/logo-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="./contrib/logo-light.svg">
    <img alt="zoxide logo" src="./contrib/logo-light.svg" height="128" width="128">
  </picture>
  <br />
  zoxide
</h1>

[![crates.io][crates.io-badge]][crates.io]
[![Downloads][downloads-badge]][releases]
[![Built with Nix][builtwithnix-badge]][builtwithnix]

zoxide 是一个**更智能的 `cd` 命令**，灵感来自 z 和 autojump。

它会记住你最常使用的目录，让你只需敲几个键就能「跳转」过去。<br />
zoxide 支持所有主流 Shell。

[快速开始](#快速开始) •
[安装](#安装) •
[配置](#配置) •
[第三方集成](#第三方集成)

</div>

## 快速开始

![Tutorial][tutorial]

```sh
z foo              # cd 进入匹配 foo 且排名最高的目录
z foo bar          # cd 进入同时匹配 foo 和 bar 且排名最高的目录
z foo /            # cd 进入以 foo 开头的子目录

z ~/foo            # z 也能像普通的 cd 命令一样使用
z foo/             # cd 进入相对路径
z ..               # cd 进入上一级目录
z -                # cd 进入上一个所在目录

zi foo             # 交互式选择后 cd 进入（使用 fzf）

z foo<SPACE><TAB>  # 显示交互式补全（仅支持 bash 4.4+/fish/zsh）
```

更多关于匹配算法的说明请见[此处][algorithm-matching]。

## 安装

只需 4 步即可安装 zoxide：

1. **安装二进制文件**

   zoxide 可在大多数主流平台上运行。如果你的平台未列在下方，请[提交 issue][issues]。

   <details>
   <summary>Linux / WSL</summary>

   > 推荐使用安装脚本安装 zoxide：
   >
   > ```sh
   > curl -sSfL https://raw.githubusercontent.com/ajeetdsouza/zoxide/main/install.sh | sh
   > ```
   >
   > 或者，你也可以使用包管理器：
   >
   > | 发行版            | 软件源                  | 安装命令                                                          |
   > | ----------------- | ----------------------- | ----------------------------------------------------------------- |
   > | **_任意_**        | **[crates.io]**         | `cargo install zoxide --locked`                                   |
   > | _任意_            | [conda-forge]           | `conda install -c conda-forge zoxide`                             |
   > | _任意_            | [guix]                  | `guix install zoxide`                                             |
   > | _任意_            | [Linuxbrew]             | `brew install zoxide`                                             |
   > | _任意_            | [nixpkgs]               | `nix-env -iA nixpkgs.zoxide`                                      |
   > | Alpine Linux 3.13+ | [Alpine Linux Packages] | `apk add zoxide`                                                  |
   > | Arch Linux        | [Arch Linux Extra]      | `pacman -S zoxide`                                                |
   > | ~~Debian~~[^1]    | ~~[Debian Packages]~~   | ~~`apt install zoxide`~~                                          |
   > | Devuan 4.0+       | [Devuan Packages]       | `apt install zoxide`                                              |
   > | Exherbo Linux     | [Exherbo packages]      | `cave resolve -x repository/rust` <br /> `cave resolve -x zoxide` |
   > | Fedora 32+        | [Fedora Packages]       | `dnf install zoxide`                                              |
   > | Gentoo            | [Gentoo Packages]       | `emerge app-shells/zoxide`                                        |
   > | Manjaro           |                         | `pacman -S zoxide`                                                |
   > | openSUSE Tumbleweed | [openSUSE Factory]    | `zypper install zoxide`                                           |
   > | ~~Parrot OS~~[^1] |                         | ~~`apt install zoxide`~~                                          |
   > | ~~Raspbian~~[^1]  | ~~[Raspbian Packages]~~ | ~~`apt install zoxide`~~                                          |
   > | Rhino Linux       | [Pacstall Packages]     | `pacstall -I zoxide-deb`                                          |
   > | Slackware 15.0+   | [SlackBuilds]           | [安装说明][slackbuilds-howto]                                     |
   > | Solus             | [Solus Packages]        | `eopkg install zoxide`                                            |
   > | ~~Ubuntu~~[^1]    | ~~[Ubuntu Packages]~~   | ~~`apt install zoxide`~~                                          |
   > | Void Linux        | [Void Linux Packages]   | `xbps-install -S zoxide`                                          |

   </details>

   <details>
   <summary>macOS</summary>

   > 使用包管理器安装 zoxide：
   >
   > | 软件源          | 安装命令                              |
   > | --------------- | ------------------------------------- |
   > | **[crates.io]** | `cargo install zoxide --locked`       |
   > | **[Homebrew]**  | `brew install zoxide`                 |
   > | [conda-forge]   | `conda install -c conda-forge zoxide` |
   > | [MacPorts]      | `port install zoxide`                 |
   > | [nixpkgs]       | `nix-env -iA nixpkgs.zoxide`          |
   >
   > 或者，在终端中运行以下命令：
   >
   > ```sh
   > curl -sSfL https://raw.githubusercontent.com/ajeetdsouza/zoxide/main/install.sh | sh
   > ```

   </details>

   <details>
   <summary>Windows</summary>

   > zoxide 支持 PowerShell，也支持在 Cygwin、Git Bash 和 MSYS2 中运行的 Shell。
   >
   > 推荐使用 `winget` 安装 zoxide：
   >
   > ```sh
   > winget install ajeetdsouza.zoxide
   > ```
   >
   > 或者，你也可以使用其他包管理器：
   >
   > | 软件源          | 安装命令                              |
   > | --------------- | ------------------------------------- |
   > | **[crates.io]** | `cargo install zoxide --locked`       |
   > | [Chocolatey]    | `choco install zoxide`                |
   > | [conda-forge]   | `conda install -c conda-forge zoxide` |
   > | [Scoop]         | `scoop install zoxide`                |
   >
   > 如果你使用 Cygwin、Git Bash 或 MSYS2，还可以使用安装脚本：
   >
   > ```sh
   > curl -sSfL https://raw.githubusercontent.com/ajeetdsouza/zoxide/main/install.sh | sh
   > ```

   </details>

   <details>
   <summary>BSD</summary>

   > 使用包管理器安装 zoxide：
   >
   > | 发行版        | 软件源          | 安装命令                        |
   > | ------------- | --------------- | ------------------------------- |
   > | **_任意_**    | **[crates.io]** | `cargo install zoxide --locked` |
   > | DragonFly BSD | [DPorts]        | `pkg install zoxide`            |
   > | FreeBSD       | [FreshPorts]    | `pkg install zoxide`            |
   > | NetBSD        | [pkgsrc]        | `pkgin install zoxide`          |
   >
   > 或者，在终端中运行以下命令：
   >
   > ```sh
   > curl -sS https://raw.githubusercontent.com/ajeetdsouza/zoxide/main/install.sh | bash
   > ```

   </details>

   <details>
   <summary>Android</summary>

   > 使用包管理器安装 zoxide：
   >
   > | 软件源     | 安装命令             |
   > | ---------- | -------------------- |
   > | [Termux]   | `pkg install zoxide` |
   >
   > 或者，在终端中运行以下命令：
   >
   > ```sh
   > curl -sS https://raw.githubusercontent.com/ajeetdsouza/zoxide/main/install.sh | bash
   > ```

   </details>

2. **在 Shell 中启用 zoxide**

   要开始使用 zoxide，需要将其初始化代码添加到你的 Shell 配置中。

   <details>
   <summary>Bash</summary>

   > 将以下内容添加到配置文件的<ins>**末尾**</ins>（通常是 `~/.bashrc`）：
   >
   > ```sh
   > eval "$(zoxide init bash)"
   > ```

   </details>

   <details>
   <summary>Elvish</summary>

   > 将以下内容添加到配置文件的<ins>**末尾**</ins>（通常是 `~/.elvish/rc.elv`）：
   >
   > ```sh
   > eval (zoxide init elvish | slurp)
   > ```
   >
   > **注意：**
   > zoxide 仅支持 elvish v0.18.0 及以上版本。

   </details>

   <details>
   <summary>Fish</summary>

   > 将以下内容添加到配置文件的<ins>**末尾**</ins>（通常是
   > `~/.config/fish/config.fish`）：
   >
   > ```sh
   > zoxide init fish | source
   > ```

   </details>

   <details>
   <summary>Nushell</summary>

   > 将以下内容添加到 env 文件的<ins>**末尾**</ins>（在 Nushell 中运行 `$nu.env-path`
   > 即可找到该文件）：
   >
   > ```sh
   > zoxide init nushell | save -f ~/.zoxide.nu
   > ```
   >
   > 然后，将以下内容添加到配置文件的<ins>**末尾**</ins>（在 Nushell 中运行
   > `$nu.config-path` 即可找到该文件）：
   >
   > ```sh
   > source ~/.zoxide.nu
   > ```
   >
   > **注意：**
   > zoxide 仅支持 Nushell v0.106.0 及以上版本。

   </details>

   <details>
   <summary>PowerShell</summary>

   > 将以下内容添加到配置文件的<ins>**末尾**</ins>（在 PowerShell 中运行
   > `echo $profile` 即可找到该文件）：
   >
   > ```powershell
   > Invoke-Expression (& { (zoxide init powershell | Out-String) })
   > ```

   </details>

   <details>
   <summary>Tcsh</summary>

   > 将以下内容添加到配置文件的<ins>**末尾**</ins>（通常是 `~/.tcshrc`）：
   >
   > ```sh
   > zoxide init tcsh > ~/.zoxide.tcsh
   > source ~/.zoxide.tcsh
   > ```

   </details>

   <details>
   <summary>Xonsh</summary>

   > 将以下内容添加到配置文件的<ins>**末尾**</ins>（通常是 `~/.xonshrc`）：
   >
   > ```python
   > execx($(zoxide init xonsh), 'exec', __xonsh__.ctx, filename='zoxide')
   > ```

   </details>

   <details>
   <summary>Zsh</summary>

   > 将以下内容添加到配置文件的<ins>**末尾**</ins>（通常是 `~/.zshrc`）：
   >
   > ```sh
   > eval "$(zoxide init zsh)"
   > ```
   >
   > 要使补全功能生效，以上这行必须添加在调用 `compinit` **之后**。你可能需要运行
   > `rm ~/.zcompdump*; compinit` 来重新生成补全缓存。

   </details>

   <details>
   <summary>任意 POSIX Shell</summary>

   > 将以下内容添加到配置文件的<ins>**末尾**</ins>：
   >
   > ```sh
   > eval "$(zoxide init posix --hook prompt)"
   > ```

   </details>

   > **注意：**
   > [Warp] 自带补全功能，因此不支持 `Space+Tab` 补全。

3. **安装 fzf** <sup>（可选）</sup>

   [fzf] 是一个命令行模糊查找工具，zoxide 使用它提供补全 / 交互式选择功能。可从[此处][fzf-installation]安装。

   > **注意：**
   > 支持的最低 fzf 版本为 v0.51.0。

4. **导入已有数据** <sup>（可选）</sup>

   如果你目前正在使用下列某个插件，可以将原有数据导入 zoxide。程序会按照各插件的标准约定自动检测数据文件。

   ```sh
   zoxide import <plugin>
   ```

   | 插件     | 命令                     |
   | -------- | ------------------------ |
   | atuin    | `zoxide import atuin`    |
   | autojump | `zoxide import autojump` |
   | fasd     | `zoxide import fasd`     |
   | z        | `zoxide import z`        |
   | z.lua    | `zoxide import z.lua`    |
   | zsh-z    | `zoxide import zsh-z`    |

## 配置

### 命令行选项

调用 `zoxide init` 时，可使用以下选项：

- `--cmd`
  - 更改 `z` 和 `zi` 命令的前缀。
  - `--cmd j` 会将命令改为 (`j`, `ji`)。
  - `--cmd cd` 会直接替换 `cd` 命令。
- `--hook <HOOK>`
  - 更改 zoxide 增加目录分数的时机：

    | Hook            | 说明                       |
    | --------------- | -------------------------- |
    | `none`          | 从不增加                   |
    | `prompt`        | 每次出现 Shell 提示符时    |
    | `pwd` （默认）  | 每次切换目录时             |

- `--no-cmd`
  - 阻止 zoxide 定义 `z` 和 `zi` 命令。
  - 如果你希望自行重新定义，这两个函数仍会以 `__zoxide_z` 和 `__zoxide_zi` 的形式存在于 Shell 中。

### 环境变量

可以使用环境变量[^2]进行配置。这些变量必须在调用 `zoxide init` **之前**设置。

- `_ZO_DATA_DIR`
  - 指定数据库文件的存放目录。
  - 默认值因操作系统而异：

    | 操作系统    | 路径                                                   | 示例                                  |
    | ----------- | ------------------------------------------------------ | ------------------------------------- |
    | Linux / BSD | `$XDG_DATA_HOME/zoxide` 或 `$HOME/.local/share/zoxide` | `/home/alice/.local/share/zoxide`     |
    | macOS       | `$XDG_DATA_HOME/zoxide` 或 `$HOME/.local/share/zoxide` | `/Users/Alice/.local/share/zoxide`    |
    | Windows     | `%LOCALAPPDATA%\zoxide`                                | `C:\Users\Alice\AppData\Local\zoxide` |

- `_ZO_ECHO`
  - 设为 `1` 时，`z` 会在跳转前先打印匹配到的目录。
- `_ZO_EXCLUDE_DIRS`
  - 将指定目录排除在数据库之外。
  - 取值为 [glob][glob] 列表，各条目之间使用操作系统对应的分隔符：

    | 操作系统            | 分隔符 | 示例                    |
    | ------------------- | ------ | ----------------------- |
    | Linux / macOS / BSD | `:`    | `$HOME:$HOME/private/*` |
    | Windows             | `;`    | `$HOME;$HOME/private/*` |

  - 默认值为 `"$HOME"`。设置此变量会**替换**默认值，因此通常需要在列表中保留 `$HOME`。
- `_ZO_FZF_OPTS`
  - 在交互式选择时传给 [fzf] 的自定义选项。完整选项列表参见 [`man fzf`][fzf-man]。
- `_ZO_MAXAGE`
  - 配置[老化算法][algorithm-aging]，用于限制数据库中条目数的上限。
  - 默认值为 10000。
- `_ZO_RESOLVE_SYMLINKS`
  - 设为 `1` 时，`z` 会先解析符号链接，再将目录加入数据库。

## 第三方集成

| 应用                  | 说明                                   | 插件                                      |
| --------------------- | -------------------------------------- | ----------------------------------------- |
| [aerc]                | 邮件客户端                             | 原生支持                                  |
| [alfred]              | macOS 启动器                           | [alfred-zoxide]                           |
| [clink]               | 改善版 Windows cmd.exe                 | [clink-zoxide]                            |
| [emacs]               | 文本编辑器                             | [zoxide.el]                               |
| [felix]               | 文件管理器                             | 原生支持                                  |
| [joshuto]             | 文件管理器                             | 原生支持                                  |
| [lf]                  | 文件管理器                             | 参见 [wiki][lf-wiki]                      |
| [nnn]                 | 文件管理器                             | [nnn-autojump]                            |
| [ranger]              | 文件管理器                             | [ranger-zoxide]                           |
| [raycast]             | macOS 启动器                           | [raycast-zoxide]                          |
| [rfm]                 | 文件管理器                             | 原生支持                                  |
| [sesh]                | `tmux` 会话管理器                      | 原生支持                                  |
| [superfile]           | 文件管理器                             | [原生支持][superfile-plugins]             |
| [telescope.nvim]      | Neovim 的模糊查找器                    | [telescope-zoxide]                        |
| [tmux-session-wizard] | `tmux` 会话管理器                      | 原生支持                                  |
| [tmux-sessionx]       | `tmux` 会话管理器                      | 原生支持                                  |
| [vim] / [neovim]      | 文本编辑器                             | [zoxide.vim]                              |
| [xplr]                | 文件管理器                             | [zoxide.xplr]                             |
| [xxh]                 | 通过 SSH 传输 Shell 配置               | [xxh-plugin-prerun-zoxide]                |
| [yazi]                | 文件管理器                             | 原生支持                                  |
| [zabb]                | 为路径查找最短的查询字符串             | 原生支持                                  |
| [zesh]                | `zellij` 会话管理器                    | 原生支持                                  |
| [zsh-autocomplete]    | zsh 实时补全                           | 原生支持                                  |

[^1]:
    Debian / Ubuntu 衍生发行版的软件包更新非常缓慢。如果你使用的是这类发行版，建议改用安装脚本。

[^2]:
    如果你不确定如何在自己的 Shell 中设置环境变量，请参阅 [wiki][wiki-env]。

[aerc]: https://github.com/rjarry/aerc
[alfred]: https://www.alfredapp.com/
[alfred-zoxide]: https://github.com/yihou/alfred-zoxide
[algorithm-aging]: https://github.com/ajeetdsouza/zoxide/wiki/Algorithm#aging
[algorithm-matching]: https://github.com/ajeetdsouza/zoxide/wiki/Algorithm#matching
[alpine linux packages]: https://pkgs.alpinelinux.org/packages?name=zoxide
[arch linux extra]: https://archlinux.org/packages/extra/x86_64/zoxide/
[builtwithnix-badge]: https://img.shields.io/badge/builtwith-nix-7d81f7?logo=nixos&logoColor=white&style=flat-square
[builtwithnix]: https://builtwithnix.org/
[chocolatey]: https://community.chocolatey.org/packages/zoxide
[clink-zoxide]: https://github.com/shunsambongi/clink-zoxide
[clink]: https://github.com/mridgers/clink
[conda-forge]: https://anaconda.org/conda-forge/zoxide
[crates.io-badge]: https://img.shields.io/crates/v/zoxide?logo=rust&logoColor=white&style=flat-square
[crates.io]: https://crates.io/crates/zoxide
[debian packages]: https://packages.debian.org/stable/admin/zoxide
[exherbo packages]: https://gitlab.exherbo.org/exherbo/rust/-/tree/master/packages/sys-apps/zoxide
[devuan packages]: https://pkginfo.devuan.org/cgi-bin/package-query.html?c=package&q=zoxide
[downloads-badge]: https://img.shields.io/github/downloads/ajeetdsouza/zoxide/total?logo=github&logoColor=white&style=flat-square
[dports]: https://github.com/DragonFlyBSD/DPorts/tree/master/sysutils/zoxide
[emacs]: https://www.gnu.org/software/emacs/
[fedora packages]: https://src.fedoraproject.org/rpms/rust-zoxide
[felix]: https://github.com/kyoheiu/felix
[freshports]: https://www.freshports.org/sysutils/zoxide/
[fzf-installation]: https://github.com/junegunn/fzf#installation
[fzf-man]: https://junegunn.github.io/fzf/reference/
[fzf]: https://github.com/junegunn/fzf
[gentoo packages]: https://packages.gentoo.org/packages/app-shells/zoxide
[glob]: https://man7.org/linux/man-pages/man7/glob.7.html
[guix]: https://packages.guix.gnu.org/packages/zoxide/
[homebrew]: https://formulae.brew.sh/formula/zoxide
[issues]: https://github.com/ajeetdsouza/zoxide/issues/new
[joshuto]: https://github.com/kamiyaa/joshuto
[lf]: https://github.com/gokcehan/lf
[lf-wiki]: https://github.com/gokcehan/lf/wiki/Integrations#zoxide
[linuxbrew]: https://formulae.brew.sh/formula-linux/zoxide
[macports]: https://ports.macports.org/port/zoxide/summary
[neovim]: https://github.com/neovim/neovim
[nixpkgs]: https://github.com/NixOS/nixpkgs/blob/master/pkgs/by-name/zo/zoxide/package.nix
[nnn-autojump]: https://github.com/jarun/nnn/blob/master/plugins/autojump
[nnn]: https://github.com/jarun/nnn
[opensuse factory]: https://build.opensuse.org/package/show/openSUSE:Factory/zoxide
[pacstall packages]: https://pacstall.dev/packages/zoxide-deb
[pkgsrc]: https://pkgsrc.se/sysutils/zoxide
[ranger-zoxide]: https://github.com/jchook/ranger-zoxide
[ranger]: https://github.com/ranger/ranger
[raspbian packages]: https://archive.raspbian.org/raspbian/pool/main/r/rust-zoxide/
[raycast]: https://www.raycast.com/
[raycast-zoxide]: https://www.raycast.com/mrpunkin/raycast-zoxide
[releases]: https://github.com/ajeetdsouza/zoxide/releases
[rfm]: https://github.com/dsxmachina/rfm
[scoop]: https://github.com/ScoopInstaller/Main/tree/master/bucket/zoxide.json
[sesh]: https://github.com/joshmedeski/sesh
[slackbuilds]: https://slackbuilds.org/repository/15.0/system/zoxide/
[slackbuilds-howto]: https://slackbuilds.org/howto/
[solus packages]: https://github.com/getsolus/packages/tree/main/packages/z/zoxide/
[superfile]: https://github.com/yorukot/superfile
[superfile-plugins]: https://superfile.dev/list/plugin-list/
[telescope-zoxide]: https://github.com/jvgrootveld/telescope-zoxide
[telescope.nvim]: https://github.com/nvim-telescope/telescope.nvim
[termux]: https://github.com/termux/termux-packages/tree/master/packages/zoxide
[tmux-session-wizard]: https://github.com/27medkamal/tmux-session-wizard
[tmux-sessionx]: https://github.com/omerxx/tmux-sessionx
[tutorial]: contrib/tutorial.gif
[ubuntu packages]: https://packages.ubuntu.com/jammy/zoxide
[vim]: https://github.com/vim/vim
[void linux packages]: https://github.com/void-linux/void-packages/tree/master/srcpkgs/zoxide
[warp]: https://www.warp.dev
[wiki-env]: https://github.com/ajeetdsouza/zoxide/wiki/HOWTO:-set-environment-variables "HOWTO: set environment variables"
[xplr]: https://github.com/sayanarijit/xplr
[xxh-plugin-prerun-zoxide]: https://github.com/xxh/xxh-plugin-prerun-zoxide
[xxh]: https://github.com/xxh/xxh
[yazi]: https://github.com/sxyazi/yazi
[zabb]: https://github.com/Mellbourn/zabb
[zesh]: https://github.com/roberte777/zesh
[zoxide.el]: https://gitlab.com/Vonfry/zoxide.el
[zoxide.vim]: https://github.com/nanotee/zoxide.vim
[zoxide.xplr]: https://github.com/sayanarijit/zoxide.xplr
[zsh-autocomplete]: https://github.com/marlonrichert/zsh-autocomplete
