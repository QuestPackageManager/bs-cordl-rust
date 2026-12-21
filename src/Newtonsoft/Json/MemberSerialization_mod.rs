use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+MemberSerialization")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "MemberSerialization")]
    enum MemberSerialization: i32 {
        Fields = 2i32,
        OptIn = 1i32,
        OptOut = 0i32,
    }
}
