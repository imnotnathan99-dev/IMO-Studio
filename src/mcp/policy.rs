// Shared by MCP discovery, direct dispatch, and the in-editor assistant.
pub fn human_only(name: &str) -> bool {
    matches!(name, "play" | "run" | "stop" | "start_stop_play" | "send_input"
        | "ui_action" | "execute_luau" | "run_luau" | "load_plugin"
        | "reload_plugin" | "unload_plugin" | "set_camera" | "frame_shot" | "shot_path")
}

#[test]
fn tools_cannot_control_tests() {
    for name in ["play","run","stop","start_stop_play","send_input","ui_action","execute_luau","run_luau","load_plugin","reload_plugin","set_camera","frame_shot","shot_path"] {
        assert!(human_only(name));
    }
    for name in ["observer_view","set_source","create_instance","read_output"] {
        assert!(!human_only(name));
    }
}
