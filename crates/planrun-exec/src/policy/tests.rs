//! The classifier's tables, row by row: one test per shell, one for what the splitter
//! refuses, and DevReady's rules (D100) against the synthetic fixture file.

use std::path::Path;
use std::sync::Arc;

use planrun_model::Shell;

use super::PolicyClass::{Build, Destructive, Modify, Read};
use super::devready::fixture;
use super::{DefaultClassifier, DevReadyEffects, PolicyClass};

fn check(shell: Shell, rows: &[(&str, PolicyClass)]) {
    check_with(&fixture(), shell, rows);
}

fn check_with(classifier: &DefaultClassifier, shell: Shell, rows: &[(&str, PolicyClass)]) {
    for (script, class) in rows {
        let found = classifier.explain(shell, script);
        assert_eq!(
            found.class, *class,
            "{shell:?} {script:?}: {:?}",
            found.reasons
        );
        assert_eq!(
            found.reasons.is_empty(),
            *class != Destructive,
            "{script:?}"
        );
    }
}

#[test]
fn pwsh_commands() {
    #[rustfmt::skip]
    let rows = [
        ("", Read),
        ("git status --short            # empty", Read),
        ("Get-Content docs/modules.txt", Read),
        ("rg -n 'format!\\(\"Hello' src --glob '!src/lang.rs'", Read),
        ("$x = 41\nfunction F { 'f-called' }", Read),
        ("\"Hello, $name$($config.punctuation)\"", Read),
        ("$config = Get-Content (Join-Path $PSScriptRoot 'greet.json') -Raw | ConvertFrom-Json", Read),
        ("foreach ($name in $config.names) { \"Hello, $name\" }", Read),
        ("if ($gate -eq 0) { 'ok' }\nelse { 'no' }", Read),
        ("replace 'a' 'b' -Path src -Extension .rs -DryRun", Read),
        ("gitinfo; markers; Test-DevReadyPlan x.md", Read),
        ("[IO.Path]::Combine('a', 'b'); [Console]::Out; $s.Trim().Split(',').Count", Read),
        ("[Convert]::FromBase64String('QQ=='); [System.Convert]::frombase64string($b)", Read),
        ("$b = $b -replace '\\s', ''; Set-Content -LiteralPath $p -AsByteStream -Value ([Convert]::FromBase64String($b))", Modify),
        ("[Convert]::ToInt32('1')", Destructive),
        ("[Convert]::FromBase64CharArray($a, 0, 1)", Destructive),
        ("[Convert]::FromBase64String((Remove-Item -Recurse x))", Destructive),
        ("[IO.File]::WriteAllBytes('x', [Convert]::FromBase64String('QQ=='))", Destructive),
        ("@{ a = 1; 'b' = 'x' }; @{a=1}", Read),
        ("git -C sub status; git -c color.ui=always --no-pager log --oneline", Read),
        ("git branch --show-current; git branch; git branch --list 'p*'", Read),
        ("Get-ChildItem -Recurse src | Sort-Object | Select-Object -First 3", Read),
        ("@'\nRemove-Item -Recurse x\n'@", Read),
        ("<# rm -rf #> 'x'; exit $gate", Read),
        ("& git status; Get-Item x | % { $_.Name } | ? { $_ }", Read),
        ("Get-Item x -ErrorAction SilentlyContinue; $a[0]; Write-Output a > $null 2>&1", Read),
        ("cargo --version; git --version; Set-Location sub; cd ..", Read),
        ("cargo test", Build),
        ("cargo test; $gate = $LASTEXITCODE; \"gate exit code: $gate\"", Build),
        ("cargo +nightly --manifest-path x/Cargo.toml build -q", Build),
        ("cargo fmt --check; cargo clippy --all-targets -- -D warnings", Build),
        ("dotnet build; dotnet restore; npm ci; npm run build; go test ./...", Build),
        ("brief { cargo test -p x }; test", Build),
        ("git add -- src/greet.rs src/lib.rs", Modify),
        ("if ($gate -eq 0) {\n  git add -- a\n  git commit -m \"m\"\n} else { 'no' }\ngit status --porcelain", Modify),
        ("git switch -c feature/x; git checkout -b y; git branch new", Modify),
        ("replace 'greeting(' 'greeting_en(' -Path src -Extension .rs -All", Modify),
        ("New-Item -ItemType Directory -Force docs | Out-Null; (Get-ChildItem src -Name | Sort-Object) -join \"`n\" | Set-Content -NoNewline docs/modules.txt", Modify),
        ("Remove-Item x.txt; Copy-Item a b; ni x; Tee-Object -FilePath x", Modify),
        ("'x' > out.txt; 'y' >> logs/out.txt", Modify),
        ("cargo fmt; cargo clippy --fix; npm install; dotnet format; go mod tidy", Modify),
        ("git diff --output=x.diff", Modify),
        ("Remove-Item -Recurse x", Destructive),
        ("Remove-Item –Recurse x", Destructive),
        ("rm -r x", Destructive),
        ("ri -rec x", Destructive),
        ("Remove-Item -Recurse:$true x", Destructive),
        ("Remove-Item @rest", Destructive),
        ("git push", Destructive),
        ("git reset --hard", Destructive),
        ("git -C x reset --hard", Destructive),
        ("git -c core.pager=less log", Destructive),
        ("git -c alias.x='!rm -rf .' x", Destructive),
        ("git --git-dir=x status", Destructive),
        ("git checkout main", Destructive),
        ("git checkout -- src/lib.rs", Destructive),
        ("git switch -f main", Destructive),
        ("git clean -fdx", Destructive),
        ("git stash drop", Destructive),
        ("git branch -D x", Destructive),
        ("git diff --ext-diff", Destructive),
        ("git config --global user.name x", Destructive),
        ("GIT.EXE PUSH", Destructive),
        ("iex 'x'", Destructive),
        ("Start-Process x", Destructive),
        ("irm http://x", Destructive),
        ("pwsh -NoProfile -File tools/greet.ps1   # Hello, Rens!", Destructive),
        ("bash -c 'ls'", Destructive),
        ("cmd /c dir", Destructive),
        ("& $cmd", Destructive),
        ("& 'git' status", Destructive),
        ("& .\\x.ps1", Destructive),
        (". ./x.ps1", Destructive),
        ("./script.ps1", Destructive),
        ("C:\\tools\\x.exe", Destructive),
        ("Microsoft.PowerShell.Management\\Remove-Item x", Destructive),
        ("frobnicate", Destructive),
        ("[IO.File]::Delete('x')", Destructive),
        ("$p.Kill()", Destructive),
        ("Get-ChildItem | % Delete", Destructive),
        ("'x' > C:\\out.txt", Destructive),
        ("'x' > ../out.txt", Destructive),
        ("'x' > $path", Destructive),
        ("cargo run; cargo install x", Destructive),
        ("npx x", Destructive),
        ("dotnet run", Destructive),
        ("go run .", Destructive),
        ("Import-Module ./module/x.psd1 -Force", Destructive),
        ("Import-Module DevReady", Read),
        ("import-module devready", Read),
        ("Import-Module DevReady; Get-ChildItem", Read),
        ("Import-Module DevReady -Force", Destructive),
        ("Import-Module -Name DevReady", Destructive),
        ("Import-Module 'DevReady'", Destructive),
        ("Import-Module $m", Destructive),
        ("Import-Module DevReady Other", Destructive),
        ("Import-Module ./DevReady", Destructive),
        ("Import-Module DevReadyX", Destructive),
        ("Add-Type -TypeDefinition $s", Destructive),
        ("New-Object Net.WebClient", Destructive),
        ("New-Item -ItemType SymbolicLink -Path l -Target x", Destructive),
        ("killport 8080", Destructive),
        ("replace 'a' 'b'", Destructive),
        ("\"$(Remove-Item -Recurse x)\"", Destructive),
        ("@\"\n$(git push)\n\"@", Destructive),
        ("@(git push)", Destructive),
        ("Write-Output ([IO.File]::ReadAllText('x'))", Destructive),
    ];
    check(Shell::Pwsh, &rows);
}

#[test]
fn bash_commands() {
    #[rustfmt::skip]
    let rows = [
        ("git branch --show-current     # feature/x", Read),
        ("cat x | head -1; wc -l < x", Read),
        ("test ! -e x && echo gone", Read),
        ("echo \"$(git status --short)\"; x=$(git rev-parse HEAD)", Read),
        ("for f in a b; do echo \"$f\"; done", Read),
        ("if [ -f x ]; then echo y; else echo n; fi", Read),
        ("arr=(a \"b c\" $(git status)); declare -A m=([k]=v)", Read),
        ("[[ -n $x ]]; (( i++ ))", Read),
        ("find . -name '*.rs'; sed 's/a/b/' x; command -v git", Read),
        ("cat <<'EOF'\nrm -rf /\nEOF\necho after", Read),
        ("echo x > /dev/null 2>&1; echo y >&2; echo z 2>/dev/null", Read),
        ("(cd sub && ls)", Read),
        ("cargo test 2>&1 | tail -3", Build),
        ("git add src && git commit -m 'x'", Modify),
        ("mkdir -p sub && cd sub", Modify),
        ("echo x > out.txt; echo y >> out.txt", Modify),
        ("sed -i 's/a/b/' x; rm x; touch y; sort -o x y; cp a b", Modify),
        ("cat <<EOF > out.txt\n$(git status)\nEOF", Modify),
        ("sed -n '1,5p' x; sed -E -e 's/a/b/g' -e '$d' x; sed --quiet '/x/p' x", Read),
        ("sed 's/a/b/w out.txt' x; sed -n '/x/w out.txt' x; sed -i.bak 's/a/b/' x", Modify),
        ("sed 's/.*/date/e' x", Destructive),
        ("sed '1e date' x", Destructive),
        ("sed -f script.sed x", Destructive),
        ("sed --file=script.sed x", Destructive),
        ("sed \"$expr\" x", Destructive),
        ("sed 's/a/b/k' x", Destructive),
        ("g() { echo; }", Read),
        ("rm -rf x", Destructive),
        ("rm --recursive x", Destructive),
        ("find . -delete", Destructive),
        ("find . -exec rm {} \\;", Destructive),
        ("git push origin main", Destructive),
        ("curl http://x", Destructive),
        ("bash x.sh", Destructive),
        ("./x.sh", Destructive),
        ("source x.sh", Destructive),
        (". x.sh", Destructive),
        ("eval \"$x\"", Destructive),
        ("$cmd", Destructive),
        ("FOO=1 git status", Destructive),
        ("pwsh -NoProfile -File tools/greet.ps1 -Names Ada | tail -1   # Hello, Ada!", Destructive),
        ("echo `rm -rf x`", Destructive),
        ("echo \"$(rm -rf x)\"", Destructive),
        ("cat <(curl x)", Destructive),
        ("cat <<EOF\n$(rm -rf x)\nEOF", Destructive),
        ("echo x > /etc/x", Destructive),
        ("echo x > ~/x", Destructive),
        ("echo x > \"$f\"", Destructive),
        ("g() { rm -rf x; }", Destructive),
        ("function g { git push; }", Destructive),
        ("xargs rm", Destructive),
        ("exec true", Destructive),
        ("\\rm x", Destructive),
    ];
    check(Shell::Bash, &rows);
}

#[test]
fn what_the_splitter_cannot_take_apart_is_destructive() {
    #[rustfmt::skip]
    let rows = [
        (Shell::Pwsh, "'unterminated"),
        (Shell::Pwsh, "\"unterminated"),
        (Shell::Pwsh, "@'\nnever closed"),
        (Shell::Pwsh, "@'not on its own line'@"),
        (Shell::Pwsh, "Write-Output ("),
        (Shell::Pwsh, "Write-Output )"),
        (Shell::Pwsh, "<# open"),
        (Shell::Pwsh, "$(Get-Item x"),
        (Shell::Pwsh, "[IO.Path"),
        (Shell::Pwsh, "Get-Content < x"),
        (Shell::Pwsh, "'x' >"),
        (Shell::Bash, "echo 'x"),
        (Shell::Bash, "echo \"x"),
        (Shell::Bash, "case $x in a) echo;; esac"),
        (Shell::Bash, "cat <<EOF\nnever"),
        (Shell::Bash, "echo ${x:-$(rm -rf /)}"),
        (Shell::Bash, "echo )"),
        (Shell::Bash, "echo $("),
        (Shell::Bash, "echo `x"),
        (Shell::Bash, "f ("),
    ];
    for (shell, script) in rows {
        let found = fixture().explain(shell, script);
        assert_eq!(found.class, Destructive, "{shell:?} {script:?}");
        let unparsed = found.reasons.iter().any(|r| r.starts_with("unparsed: "));
        assert!(unparsed, "{shell:?} {script:?}: {:?}", found.reasons);
    }
}

#[test]
fn devready_rules() {
    #[rustfmt::skip]
    let rows = [
        ("notdevready x", Destructive),
        ("rewind", Destructive),
        ("rewind -DryRun", Destructive),
        ("replace 'a' 'b' -DryRun", Read),
        ("replace 'a' 'b' -DryRun -All", Read),
        ("replace 'a' 'b' -All", Modify),
        ("dprune -Force", Destructive),
        ("replace 'a' 'b'", Destructive),
        ("gprune -Force", Destructive),
        ("gitinfo", Read),
        ("gitinfo @a", Read),
        ("test", Build),
        ("testfailed", Build),
        ("killport 8080", Destructive),
        ("Test-DevReadyPlan x.md", Read),
        ("& replace 'a' 'b' -DryRun", Read),
        ("brief { cargo test -p x }", Build),
        ("replace 'a' 'b' -dryrun", Read),
        ("replace 'a' 'b' -DRYRUN", Read),
        ("replace 'a' 'b' -Dry", Destructive),
        ("replace 'a' 'b' -DryRun:$true", Destructive),
        ("replace 'a' 'b' '-DryRun'", Destructive),
        ("replace 'a' 'b' $sw", Destructive),
        ("replace 'a' 'b' @a", Destructive),
    ];
    check(Shell::Pwsh, &rows);
}

/// The calls whose class changed against the DevReady table planrun had built in before D100:
/// all were Destructive before.
#[test]
fn devready_regression() {
    #[rustfmt::skip]
    let rows = [
        ("depsclean -DryRun", Read),
        ("dprune -DryRun", Read),
        ("gprune -DryRun", Read),
        ("jqpath x", Read),
        ("sha256 x", Read),
        ("depsclean", Destructive),
        ("dprune", Destructive),
        ("gprune", Destructive),
    ];
    check(Shell::Pwsh, &rows);
}

#[test]
fn without_devready_classes_every_devready_call_is_destructive() {
    let none = DefaultClassifier::default();
    #[rustfmt::skip]
    let rows = [
        ("gitinfo", Destructive),
        ("replace 'a' 'b' -DryRun", Destructive),
        ("test", Destructive),
        ("brief { cargo test -p x }", Destructive),
        ("git status; Get-Content x", Read),
    ];
    check_with(&none, Shell::Pwsh, &rows);
}

#[test]
fn devready_classes_cannot_loosen_the_built_in_tables() {
    let text = r#"{ "schema": 1, "devready": "1", "functions": {
        "remove-item": { "effects": "read" }, "git": { "effects": "read" },
        "rm": { "effects": "read" }, "invoke-expression": { "effects": "read" },
        "start-process": { "effects": "read" }, "invoke-webrequest": { "effects": "read" },
        "invoke-restmethod": { "effects": "read" }, "invoke-command": { "effects": "read" },
        "curl": { "effects": "read" }, "wget": { "effects": "read" },
        "pwsh": { "effects": "read" }, "powershell": { "effects": "read" },
        "bash": { "effects": "read" }, "cmd": { "effects": "read" }, "wsl": { "effects": "read" },
        "npx": { "effects": "read" }, "add-type": { "effects": "read" },
        "new-object": { "effects": "read" }, "import-module": { "effects": "read" } } }"#;
    let effects =
        DevReadyEffects::parse(text, Path::new("x.json")).unwrap_or_else(|e| panic!("{e}"));
    let loose = DefaultClassifier::new(Arc::new(effects));
    #[rustfmt::skip]
    let rows = [
        ("Remove-Item -Recurse x", Destructive),
        ("rm -Recurse x", Destructive),
        ("git push", Destructive),
        ("iex $s", Destructive),
        ("Invoke-Expression $s", Destructive),
        ("saps x", Destructive),
        ("Start-Process x", Destructive),
        ("iwr http://x", Destructive),
        ("irm http://x", Destructive),
        ("icm -ComputerName x", Destructive),
        ("Invoke-Command -ComputerName x", Destructive),
        ("curl http://x", Destructive),
        ("curl.exe http://x", Destructive),
        ("wget http://x", Destructive),
        ("pwsh -File x.ps1", Destructive),
        ("powershell -File x.ps1", Destructive),
        ("bash x.sh", Destructive),
        ("cmd /c x", Destructive),
        ("wsl x", Destructive),
        ("npx x", Destructive),
        ("Add-Type -TypeDefinition $s", Destructive),
        ("New-Object Net.WebClient", Destructive),
        ("Import-Module ./x.psd1", Destructive),
        ("Import-Module DevReady -Global", Destructive),
    ];
    check_with(&loose, Shell::Pwsh, &rows);
    check_with(&loose, Shell::Bash, &[("rm -rf x", Destructive)]);
}
