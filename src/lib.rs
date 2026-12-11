use zed_extension_api::{
    self as zed, serde_json, settings::LspSettings, DebugAdapterBinary, DebugConfig, DebugRequest, DebugScenario, DebugTaskDefinition, LanguageServerId,
    Result, StartDebuggingRequestArguments, StartDebuggingRequestArgumentsRequest,
};

struct BurnExtension;

impl BurnExtension {
    fn find_burn(worktree: &zed::Worktree) -> String {
        if let Some(path) = worktree.which("burn") {
            return path;
        }
        let env = worktree.shell_env();
        let var = |name: &str| env.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()).filter(|v| !v.is_empty());
        if let Some(home) = var("BURN_HOME") {
            return format!("{}/bin/burn", home);
        }
        match var("HOME") {
            Some(home) => format!("{}/.burn/bin/burn", home),
            None => "burn".to_string(),
        }
    }
}

impl zed::Extension for BurnExtension {
    fn new() -> Self {
        BurnExtension
    }

    fn language_server_command(&mut self, _id: &LanguageServerId, worktree: &zed::Worktree) -> Result<zed::Command> {
        let binary = LspSettings::for_worktree("burn", worktree).ok().and_then(|s| s.binary);
        let command = binary.as_ref().and_then(|b| b.path.clone()).unwrap_or_else(|| Self::find_burn(worktree));
        let args = binary.and_then(|b| b.arguments).unwrap_or_else(|| vec!["lsp".to_string()]);
        Ok(zed::Command {
            command,
            args,
            env: worktree.shell_env(),
        })
    }

    fn get_dap_binary(
        &mut self,
        adapter_name: String,
        config: DebugTaskDefinition,
        user_provided_debug_adapter_path: Option<String>,
        worktree: &zed::Worktree,
    ) -> Result<DebugAdapterBinary, String> {
        let json: serde_json::Value = serde_json::from_str(&config.config).map_err(|e| format!("the Burn debug configuration is not valid JSON: {e}"))?;
        let request = self.dap_request_kind(adapter_name, json.clone())?;
        let cwd = json
            .get("cwd")
            .and_then(|v| v.as_str())
            .map(String::from)
            .or_else(|| Some(worktree.root_path()));
        Ok(DebugAdapterBinary {
            command: Some(user_provided_debug_adapter_path.unwrap_or_else(|| Self::find_burn(worktree))),
            arguments: vec!["debug".to_string(), "--dap".to_string()],
            envs: worktree.shell_env(),
            cwd,
            connection: None,
            request_args: StartDebuggingRequestArguments {
                configuration: config.config,
                request,
            },
        })
    }

    fn dap_request_kind(&mut self, _adapter_name: String, config: serde_json::Value) -> Result<StartDebuggingRequestArgumentsRequest, String> {
        match config.get("request").and_then(|v| v.as_str()) {
            Some("launch") => Ok(StartDebuggingRequestArgumentsRequest::Launch),
            Some(other) => Err(format!("Burn programs are debugged with \"request\": \"launch\", not \"{other}\"")),
            None => Err("the Burn debug configuration needs \"request\": \"launch\"".to_string()),
        }
    }

    fn dap_config_to_scenario(&mut self, config: DebugConfig) -> Result<DebugScenario, String> {
        match config.request {
            DebugRequest::Launch(launch) => {
                let json = serde_json::json!({
                    "request": "launch",
                    "program": launch.program,
                    "args": launch.args,
                    "cwd": launch.cwd,
                    "stopOnEntry": config.stop_on_entry.unwrap_or(false),
                });
                Ok(DebugScenario {
                    label: config.label,
                    adapter: config.adapter,
                    build: None,
                    config: json.to_string(),
                    tcp_connection: None,
                })
            }
            DebugRequest::Attach(_) => Err("Burn programs are launched by the debugger; attaching is not supported".to_string()),
        }
    }
}

zed::register_extension!(BurnExtension);
