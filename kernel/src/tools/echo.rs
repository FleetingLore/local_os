use fs::{Node, NodeType};

pub struct Echo;
pub static ECHO: Echo = Echo;
impl Node for Echo {
    fn name(&self) -> &str {
        "echo"
    }
    fn node_type(&self) -> NodeType {
        NodeType::Tool
    }
    fn run(&self, args: &[&str]) {
        for a in args {
            crate::arch::serial::puts(a);
            crate::arch::serial::puts(" ");
        }
        crate::arch::serial::puts("\n");
    }
}
