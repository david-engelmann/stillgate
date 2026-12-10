//! Static shell completion scripts for `stillgate`.

const BASH: &str = r#"_stillgate() {
    local cur prev opts line
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    if [ "${COMP_CWORD}" -gt 0 ]; then
        prev="${COMP_WORDS[COMP_CWORD-1]}"
    else
        prev=""
    fi
    if [[ "${cur}" == "=" && "${COMP_CWORD}" -ge 1 ]]; then
        prev="${COMP_WORDS[COMP_CWORD-1]}"
        cur=""
    elif [[ "${prev}" == "=" && "${COMP_CWORD}" -ge 2 ]]; then
        prev="${COMP_WORDS[COMP_CWORD-2]}"
    elif [[ "${cur}" == --*=* ]]; then
        prev="${cur%%=*}"
        cur="${cur#*=}"
    fi
    opts="-h --help -V --version --protection --workflows --history --repos --branch --json --markdown --check --completions"

    case "${prev}" in
        --protection|--history|--repos)
            while IFS= read -r line; do COMPREPLY+=("${line}"); done < <(compgen -f -- "${cur}")
            compopt -o filenames 2>/dev/null || true
            return 0
            ;;
        --workflows)
            while IFS= read -r line; do COMPREPLY+=("${line}"); done < <(compgen -d -- "${cur}")
            compopt -o filenames 2>/dev/null || true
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
    _arguments -s \
        '(-h --help)'{-h,--help}'[Show help message and exit]' \
        '(-V --version)'{-V,--version}'[Show version number and exit]' \
        '--protection=[Branch protection or ruleset export JSON]:file:_files' \
        '--workflows=[Folder of workflow definitions]:directory:_files -/' \
        '--history=[Execution history export JSON]:file:_files' \
        '--repos=[Offline multi-repo manifest JSON]:file:_files' \
        '--branch=[Branch the protection export covers]:branch:' \
        '(--markdown)--json[Print the JSON rendering]' \
        '(--json)--markdown[Print the Markdown table rendering]' \
        '--check[Exit 1 when the report names at least one paper check]' \
        '--completions=[Print shell completion script]:shell:(bash zsh fish powershell)'
}

_stillgate "$@"
"#;

const FISH: &str = r#"complete -c stillgate -s h -l help -d 'Show help message and exit'
complete -c stillgate -s V -l version -d 'Show version number and exit'
complete -c stillgate -l protection -r -F -d 'Branch protection or ruleset export JSON'
complete -c stillgate -l workflows -x -a '(__fish_complete_directories)' -d 'Folder of workflow definitions'
complete -c stillgate -l history -r -F -d 'Execution history export JSON'
complete -c stillgate -l repos -r -F -d 'Offline multi-repo manifest JSON'
complete -c stillgate -l branch -x -d 'Branch the protection export covers'
complete -c stillgate -l json -d 'Print the JSON rendering'
complete -c stillgate -l markdown -d 'Print the Markdown table rendering'
complete -c stillgate -l check -d 'Exit 1 when the report names at least one paper check'
complete -c stillgate -l completions -x -a 'bash zsh fish powershell' -d 'Print shell completion script'
"#;

const POWERSHELL: &str = r#"Register-ArgumentCompleter -Native -CommandName stillgate -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $flags = @(
        '-h', '--help', '-V', '--version', '--protection', '--workflows',
        '--history', '--repos', '--branch', '--json', '--markdown', '--check',
        '--completions'
    )
    $previous = $commandAst.CommandElements |
        Select-Object -Skip 1 |
        Where-Object { $_.Extent.EndOffset -lt $cursorPosition } |
        Select-Object -Last 1
    if ($previous -and $previous.Extent.Text -eq '--completions') {
        'bash', 'zsh', 'fish', 'powershell' |
            Where-Object { $_ -like "$wordToComplete*" } |
            ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
            }
        return
    }
    if ($previous -and $previous.Extent.Text -in @('--protection', '--history', '--repos')) {
        Get-ChildItem -Path "$wordToComplete*" -ErrorAction SilentlyContinue |
            ForEach-Object {
                $val = if ($_.FullName -match "[\s']") { "'" + ($_.FullName -replace "'", "''") + "'" } else { $_.FullName }
                [System.Management.Automation.CompletionResult]::new($val, $_.Name, 'ParameterValue', $_.FullName)
            }
        return
    }
    if ($previous -and $previous.Extent.Text -eq '--workflows') {
        Get-ChildItem -Directory -Path "$wordToComplete*" -ErrorAction SilentlyContinue |
            ForEach-Object {
                $val = if ($_.FullName -match "[\s']") { "'" + ($_.FullName -replace "'", "''") + "'" } else { $_.FullName }
                [System.Management.Automation.CompletionResult]::new($val, $_.Name, 'ParameterValue', $_.FullName)
            }
        return
    }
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
