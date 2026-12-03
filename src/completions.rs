//! Static shell completion scripts for `stillgate`.

const BASH: &str = r#"_stillgate() {
    local cur prev opts
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    opts="-h --help -V --version --protection --workflows --history --branch --json --markdown --check --completions"

    case "${prev}" in
        --protection|--history)
            COMPREPLY=( $(compgen -f -- "${cur}") )
            return 0
            ;;
        --workflows)
            COMPREPLY=( $(compgen -d -- "${cur}") )
            return 0
            ;;
        --branch)
            return 0
            ;;
        --completions)
            COMPREPLY=( $(compgen -W "bash zsh fish powershell" -- "${cur}") )
            return 0
            ;;
    esac

    if [[ "${cur}" == -* ]]; then
        COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
        return 0
    fi
}
complete -F _stillgate stillgate
"#;

const ZSH: &str = r#"#compdef stillgate

_stillgate() {
    _arguments -s         '(-h --help)'{-h,--help}'[Show help message and exit]'         '(-V --version)'{-V,--version}'[Show version number and exit]'         '--protection[Branch protection or ruleset export JSON]:file:_files'         '--workflows[Folder of workflow definitions]:directory:_files -/'         '--history[Execution history export JSON]:file:_files'         '--branch[Branch the protection export covers]:branch:'         '--json[Print the JSON rendering]'         '--markdown[Print the Markdown table rendering]'         '--check[Exit 1 when the report names at least one paper check]'         '--completions[Print shell completion script]:shell:(bash zsh fish powershell)'
}

_stillgate "$@"
"#;

const FISH: &str = r#"complete -c stillgate -s h -l help -d 'Show help message and exit'
complete -c stillgate -s V -l version -d 'Show version number and exit'
complete -c stillgate -l protection -r -F -d 'Branch protection or ruleset export JSON'
complete -c stillgate -l workflows -r -a '(__fish_complete_directories)' -d 'Folder of workflow definitions'
complete -c stillgate -l history -r -F -d 'Execution history export JSON'
complete -c stillgate -l branch -r -d 'Branch the protection export covers'
complete -c stillgate -l json -d 'Print the JSON rendering'
complete -c stillgate -l markdown -d 'Print the Markdown table rendering'
complete -c stillgate -l check -d 'Exit 1 when the report names at least one paper check'
complete -c stillgate -l completions -r -f -a 'bash zsh fish powershell' -d 'Print shell completion script'
"#;

const POWERSHELL: &str = r#"Register-ArgumentCompleter -Native -CommandName stillgate -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $flags = @(
        '-h', '--help', '-V', '--version', '--protection', '--workflows',
        '--history', '--branch', '--json', '--markdown', '--check', '--completions'
    )
    foreach ($flag in $flags) {
        if ($flag -like "$wordToComplete*") {
            [System.Management.Automation.CompletionResult]::new($flag, $flag, 'ParameterName', $flag)
        }
    }
}
"#;

pub fn script(shell: &str) -> Option<&'static str> {
    match shell {
        "bash" => Some(BASH),
        "zsh" => Some(ZSH),
        "fish" => Some(FISH),
        "powershell" => Some(POWERSHELL),
        _ => None,
    }
}
