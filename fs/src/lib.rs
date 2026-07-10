#![cfg_attr(not(test), no_std)]

//! 节点文件系统——`::` 路径，委托驱动。
//!
//! 每个节点的 `resolve` 要么返回数据，要么返回一个委托（子节点名列表）。
//! 调用者根据返回类型决定继续走还是停下来。

pub const SEP: &str = "::";

/// 解析结果：数据 或 委托
pub enum Lookup<'a> {
    Data(&'a [u8]),
    Delegation(&'a [&'a dyn Node]),
}

/// 执行工具，通过 output 回调输出文本（回调不应保存引用）
pub trait Node: Sync {
    fn name(&self) -> &str;
    /// 解析：如果是数据节点返回 Data，如果是委托节点返回 Delegation（子节点名列表）
    fn lookup(&self) -> Lookup<'_>;
    fn write(&mut self, _data: &[u8]) {}
    fn run(&self, output: &mut dyn FnMut(&str), _args: &[&str]) {}
}

pub fn resolve<'a>(root: &'a dyn Node, path: &str) -> Option<&'a dyn Node> {
    let mut current: &dyn Node = root;
    for seg in split_path(path) {
        match current.lookup() {
            Lookup::Data(_) => return None,
            Lookup::Delegation(list) => {
                current = *list.iter().find(|n| n.name() == seg)?;
            }
        }
    }
    Some(current)
}

/// 沿路径不断解析，直到拿到 Data
pub fn get<'a>(root: &'a dyn Node, path: &str) -> Option<&'a [u8]> {
    let node = resolve(root, path)?;
    match node.lookup() {
        Lookup::Data(d) => Some(d),
        Lookup::Delegation(_) => None,
    }
}

/// 拿到某个路径下的委托列表（比如 `::` 列出 root 下所有子节点）
pub fn list<'a>(root: &'a dyn Node, path: &str) -> Option<&'a [&'a dyn Node]> {
    let node = resolve(root, path)?;
    match node.lookup() {
        Lookup::Delegation(d) => Some(d),
        _ => None,
    }
}

fn split_path(path: &str) -> impl Iterator<Item = &str> {
    path.split(SEP).filter(|s| !s.is_empty())
}
