use crate::tools;
use fs::{Node, NodeType};

pub struct RootDir;
pub static ROOT: RootDir = RootDir;

static CHILDREN: [&dyn Node; 2] = [&tools::ls::LS, &tools::echo::ECHO];

impl Node for RootDir {
    fn name(&self) -> &str {
        "root"
    }
    fn node_type(&self) -> NodeType {
        NodeType::Dir
    }
    fn children(&self) -> &[&dyn Node] {
        &CHILDREN
    }
}
