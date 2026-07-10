use fs::{Lookup, Node};

pub struct Echo;
pub static ECHO: Echo = Echo;

static NO_CHILDREN: [&dyn Node; 0] = [];

impl Node for Echo {
    fn name(&self) -> &str {
        "echo"
    }
    fn lookup(&self) -> Lookup<'_> {
        Lookup::Delegation(&NO_CHILDREN)
    }
    fn run(&self, output: &mut dyn FnMut(&str), args: &[&str]) {
        for a in args {
            output(a);
            output(" ");
        }
        output("\n");
    }
}
