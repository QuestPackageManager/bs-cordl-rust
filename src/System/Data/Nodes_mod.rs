use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Nodes")]
cordl_type! {
    #[il2cpp("System.Data", "Nodes")]
    enum Nodes: i32 {
        Binop = 3i32,
        BinopSpec = 4i32,
        Call = 6i32,
        Const = 7i32,
        Conv = 10i32,
        Name = 8i32,
        Noop = 0i32,
        Paren = 9i32,
        Unop = 1i32,
        UnopSpec = 2i32,
        Zop = 5i32,
    }
}
