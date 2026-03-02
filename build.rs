use embed_manifest::embed_manifest;
use embed_manifest::new_manifest;
use embed_manifest::manifest::ExecutionLevel;

fn main() {
    embed_manifest(
        new_manifest("SteamFirewallToggle")
            .requested_execution_level(ExecutionLevel::RequireAdministrator),
    )
    .expect("Failed to embed manifest");
}
