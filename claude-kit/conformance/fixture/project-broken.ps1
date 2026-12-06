# Conformance fixture: a project.ps1 that fails to load. Hooks must still exit 0, silently, and log an error.
throw 'fixture load failure'
