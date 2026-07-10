use crate::tools;
use fs::{Lookup, Node};

pub struct RootDir;
pub static ROOT: RootDir = RootDir;

static CHILDREN: [&dyn Node; 2] = [&tools::ls::LS, &tools::echo::ECHO];

impl Node for RootDir {
    fn name(&self) -> &str {
        "root"
    }
    fn lookup(&self) -> Lookup<'_> {
        Lookup::Delegation(&CHILDREN)
    }
}
