# SVN Manager

Interface gráfica em Rust + Slint para facilitar o uso do SVN no Linux.

## Estrutura do Projeto

```
svn/
├── Cargo.toml          # Dependências do projeto
├── build.rs            # Script de build para compilar Slint
├── src/
│   ├── main.rs         # Ponto de entrada e integração com UI
│   └── svn_backend.rs  # Lógica de backend para comandos SVN
└── ui/
    └── svn_interface.slint  # Interface gráfica em Slint
```

## Funcionalidades

- ✅ Status (svn status)
- ✅ Update (svn update)
- ✅ Commit com mensagem (svn commit)
- ✅ Adicionar arquivos (svn add)
- ✅ Ver diferenças (svn diff)
- ✅ Histórico de commits (svn log)
- ✅ Informações do repositório (svn info)

## Pré-requisitos

- Rust (rustc e cargo)
- SVN instalado no sistema
- Dependências do Slint:

  ```bash
  # Ubuntu/Debian
  sudo apt-get install libfontconfig1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev

  # Fedora
  sudo dnf install fontconfig-devel libxcb-devel libxkbcommon-devel openssl-devel
  ```

## Como Compilar e Executar

```bash
# Compilar
cargo build --release

# Executar
cargo run --release
```

## Como Usar

1. Abra o programa
2. Use os botões para executar operações SVN
3. Para commit: digite a mensagem e clique em "✅ Commit"
4. Para adicionar arquivo: digite o caminho e clique em "➕ Add"
5. Os resultados aparecem na área de output

## Tecnologias

- **Rust**: Linguagem de programação
- **Slint**: Framework para interface gráfica
- **SVN**: Sistema de controle de versão

## Licença

MIT
