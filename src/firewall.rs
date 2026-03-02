use std::marker::PhantomData;
use std::path::Path;
use windows::core::BSTR;
use windows::Win32::Foundation::VARIANT_BOOL;
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwPolicy2, INetFwRule, INetFwRules, NetFwPolicy2, NetFwRule, NET_FW_ACTION_BLOCK,
    NET_FW_IP_PROTOCOL_ANY, NET_FW_RULE_DIRECTION, NET_FW_RULE_DIR_IN, NET_FW_RULE_DIR_OUT,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};

const RULE_PREFIX: &str = "Steam Firewall Toggle";
const RULE_INBOUND: &str = "Steam Firewall Toggle - Block Inbound";
const RULE_OUTBOUND: &str = "Steam Firewall Toggle - Block Outbound";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockStatus {
    NoRules,
    Blocked,
    Unblocked,
    Inconsistent,
}

/// RAII guard for COM initialization.
/// !Send + !Sync: COM apartment-threaded objects must stay on the initializing thread.
pub struct ComGuard {
    _not_send_sync: PhantomData<*const ()>,
}

impl ComGuard {
    pub fn init() -> windows::core::Result<Self> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        }
        Ok(Self {
            _not_send_sync: PhantomData,
        })
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

fn get_policy() -> windows::core::Result<INetFwPolicy2> {
    unsafe { CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER) }
}

fn get_rules(policy: &INetFwPolicy2) -> windows::core::Result<INetFwRules> {
    unsafe { policy.Rules() }
}

fn find_rule(rules: &INetFwRules, name: &str) -> Option<INetFwRule> {
    unsafe { rules.Item(&BSTR::from(name)).ok() }
}

/// Query the current block status for the given steam.exe path.
pub fn get_block_status(steam_exe: &Path) -> windows::core::Result<BlockStatus> {
    let policy = get_policy()?;
    let rules = get_rules(&policy)?;

    let in_rule = find_rule(&rules, RULE_INBOUND);
    let out_rule = find_rule(&rules, RULE_OUTBOUND);

    match (&in_rule, &out_rule) {
        (None, None) => Ok(BlockStatus::NoRules),
        (Some(inr), Some(outr)) => unsafe {
            let in_app = inr.ApplicationName()?.to_string();
            let out_app = outr.ApplicationName()?.to_string();
            let target = steam_exe.to_string_lossy();

            if !in_app.eq_ignore_ascii_case(&target)
                || !out_app.eq_ignore_ascii_case(&target)
            {
                return Ok(BlockStatus::Inconsistent);
            }

            let in_enabled = inr.Enabled()?.as_bool();
            let out_enabled = outr.Enabled()?.as_bool();
            match (in_enabled, out_enabled) {
                (true, true) => Ok(BlockStatus::Blocked),
                (false, false) => Ok(BlockStatus::Unblocked),
                _ => Ok(BlockStatus::Inconsistent),
            }
        },
        _ => Ok(BlockStatus::Inconsistent),
    }
}

/// Create inbound + outbound block rules for steam.exe.
pub fn create_block_rules(steam_exe: &Path) -> windows::core::Result<()> {
    let policy = get_policy()?;
    let rules = get_rules(&policy)?;
    let exe_path = BSTR::from(steam_exe.to_string_lossy().as_ref());

    remove_rule_if_exists(&rules, RULE_INBOUND)?;
    remove_rule_if_exists(&rules, RULE_OUTBOUND)?;

    create_single_rule(&rules, RULE_INBOUND, &exe_path, NET_FW_RULE_DIR_IN)?;
    create_single_rule(&rules, RULE_OUTBOUND, &exe_path, NET_FW_RULE_DIR_OUT)?;

    Ok(())
}

fn remove_rule_if_exists(rules: &INetFwRules, name: &str) -> windows::core::Result<()> {
    if find_rule(rules, name).is_some() {
        unsafe {
            rules.Remove(&BSTR::from(name))?;
        }
    }
    Ok(())
}

fn create_single_rule(
    rules: &INetFwRules,
    name: &str,
    app_path: &BSTR,
    direction: NET_FW_RULE_DIRECTION,
) -> windows::core::Result<()> {
    unsafe {
        let rule: INetFwRule = CoCreateInstance(&NetFwRule, None, CLSCTX_INPROC_SERVER)?;
        rule.SetName(&BSTR::from(name))?;
        rule.SetDescription(&BSTR::from("Created by Steam Firewall Toggle"))?;
        rule.SetApplicationName(app_path)?;
        rule.SetProtocol(NET_FW_IP_PROTOCOL_ANY.0 as i32)?;
        rule.SetDirection(direction)?;
        rule.SetAction(NET_FW_ACTION_BLOCK)?;
        rule.SetEnabled(VARIANT_BOOL::from(false))?;
        rule.SetGrouping(&BSTR::from(RULE_PREFIX))?;
        rules.Add(&rule)?;
    }
    Ok(())
}

/// Enable or disable the existing block rules.
/// Returns an error if either rule is missing.
pub fn set_rules_enabled(enabled: bool) -> windows::core::Result<()> {
    let policy = get_policy()?;
    let rules = get_rules(&policy)?;

    let vb = VARIANT_BOOL::from(enabled);

    let in_rule = find_rule(&rules, RULE_INBOUND)
        .ok_or_else(|| windows::core::Error::new(windows::core::HRESULT(-1), "Inbound rule not found"))?;
    let out_rule = find_rule(&rules, RULE_OUTBOUND)
        .ok_or_else(|| windows::core::Error::new(windows::core::HRESULT(-1), "Outbound rule not found"))?;

    unsafe {
        in_rule.SetEnabled(vb)?;
        out_rule.SetEnabled(vb)?;
    }

    Ok(())
}
