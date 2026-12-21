use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+StackGuard")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "StackGuard", feature = "System+Threading+Tasks+StackGuard")]
    class StackGuard: __il::Il2CppObject {
        fields {
            pub m_inliningDepth: i32,
        }
        methods {
            inst fn EndInliningScope();
            ctor fn New();
            inst fn TryBeginInliningScope() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
