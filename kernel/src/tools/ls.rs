use fs::{Lookup, Node};

pub struct Ls;
pub static LS: Ls = Ls;

static NO_CHILDREN: [&dyn Node; 0] = [];

impl Node for Ls {
    fn name(&self) -> &str {
        "ls"
    }
    fn lookup(&self) -> Lookup<'_> {
        Lookup::Delegation(&NO_CHILDREN)
    }
    fn run(&self, output: &mut dyn FnMut(&str), _args: &[&str]) {
        if let Some(children) = fs::list(crate::runtime::root(), "") {
            for child in children {
                output(child.name());
                output("\n");
            }
        } else {
            output("(dir empty)\n");
        }
    }
}
