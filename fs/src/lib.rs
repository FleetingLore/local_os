#![cfg_attr(not(test), no_std)]

//! 节点文件系统——离散节点，`::` 路径, 文件即目录。

pub const SEP: &str = "::";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NodeType {
    File,
    Dir,
    Tool,
}

pub trait Node: Sync {
    fn name(&self) -> &str;
    fn node_type(&self) -> NodeType;
    fn children(&self) -> &[&dyn Node] {
        &[]
    }
    fn read(&self, _buf: &mut [u8]) -> usize {
        0
    }
    fn write(&mut self, _data: &[u8]) {}
    fn run(&self, _args: &[&str]) {}
}

pub fn split_path(path: &str) -> impl Iterator<Item = &str> {
    path.split(SEP).filter(|s| !s.is_empty())
}

pub fn resolve<'a>(root: &'a dyn Node, path: &str) -> Option<&'a dyn Node> {
    let mut current: &dyn Node = root;
    'outer: for seg in split_path(path) {
        for child in current.children() {
            if child.name() == seg {
                current = *child;
                continue 'outer;
            }
        }
        return None;
    }
    Some(current)
}
