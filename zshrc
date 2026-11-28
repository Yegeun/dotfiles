# Kiro CLI pre block. Keep at the top of this file.
[[ -f "${HOME}/Library/Application Support/kiro-cli/shell/zshrc.pre.zsh" ]] && builtin source "${HOME}/Library/Application Support/kiro-cli/shell/zshrc.pre.zsh"
if [[ -r "${XDG_CACHE_HOME:-$HOME/.cache}/p10k-instant-prompt-${(%):-%n}.zsh" ]]; then
  source "${XDG_CACHE_HOME:-$HOME/.cache}/p10k-instant-prompt-${(%):-%n}.zsh"
fi

# Path to your Oh My Zsh installation.
export ZSH="$HOME/.oh-my-zsh"

ZSH_THEME="powerlevel10k/powerlevel10k"
zstyle ':omz:update' mode reminder  # just remind me to update when it's time

# Example format: plugins=(rails git textmate ruby lighthouse)
plugins=(git)

DISABLE_AUTO_TITLE="true"

source $ZSH/oh-my-zsh.sh

# fzf key bindings and completion
source /opt/homebrew/opt/fzf/shell/key-bindings.zsh
source /opt/homebrew/opt/fzf/shell/completion.zsh

# aliases
alias zshconfig="nvim ~/.zshrc"
alias lg="lazygit"
alias t="$HOME/dotfiles/herdr-sessionizer"   # pick a project, open its Herdr workspace
alias routines="$HOME/dotfiles/routines/status"
alias ta="herdr"   # attach to the running Herdr session, or start it
alias updatenotes='cd ~/Vault/cs-notes && git pull && git add . && git commit -m "$(date +%Y-%m-%d)" && git push'

# Lazy load nvm
export NVM_DIR="$HOME/.nvm"
alias nvm="unalias nvm; [ -s /opt/homebrew/opt/nvm/nvm.sh ] && . /opt/homebrew/opt/nvm/nvm.sh; nvm \$@"

# To customize prompt, run `p10k configure` or edit ~/.p10k.zsh.
[[ ! -f ~/.p10k.zsh ]] || source ~/.p10k.zsh

# asdf version manager (0.16+ is a Go binary; no asdf.sh to source)
export PATH="${ASDF_DATA_DIR:-$HOME/.asdf}/shims:$PATH"

# Kiro CLI post block. Keep at the bottom of this file.
[[ -f "${HOME}/Library/Application Support/kiro-cli/shell/zshrc.post.zsh" ]] && builtin source "${HOME}/Library/Application Support/kiro-cli/shell/zshrc.post.zsh"
export PATH="$HOME/.local/bin:$PATH"

# bun completions
[ -s "/Users/yegeunji/.bun/_bun" ] && source "/Users/yegeunji/.bun/_bun"

# bun
export BUN_INSTALL="$HOME/.bun"
export PATH="$BUN_INSTALL/bin:$PATH"

# Keys for this machine (~/dotfiles/.env, never committed). Every name in it is exported.
if [[ -f "${HOME}/dotfiles/.env" ]]; then
  set -a; source "${HOME}/dotfiles/.env"; set +a
fi
