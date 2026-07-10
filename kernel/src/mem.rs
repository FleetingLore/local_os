//! 简单 bump 分配器——只增不减，给节点用。

static mut HEAP_TOP: usize = 0;
static mut HEAP_END: usize = 0;

/// 初始化（由 _start 调用一次）
pub unsafe fn init(start: usize, size: usize) {
    HEAP_TOP = start;
    HEAP_END = start + size;
}

/// 分配 size 字节，返回指针。失败 panic。
#[allow(dead_code)]
pub fn alloc(size: usize) -> *mut u8 {
    unsafe {
        let ptr = HEAP_TOP;
        if ptr + size > HEAP_END {
            panic!("out of memory");
        }
        HEAP_TOP += size;
        ptr as *mut u8
    }
}
