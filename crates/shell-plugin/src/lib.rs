pub struct PluginContext;

pub trait ShellPlugin {
    fn register(&self, _ctx: &mut PluginContext);
}
