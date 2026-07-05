use fs::{Node, NodeType};

pub struct Ls;
pub static LS: Ls = Ls;
impl Node for Ls {
    fn name(&self) -> &str {
        "ls"
    }
    fn node_type(&self) -> NodeType {
        NodeType::Tool
    }
    fn run(&self, _args: &[&str]) {
        // 暂时用串口输出
        crate::arch::serial::puts("(dir empty)\n");
    }
}
