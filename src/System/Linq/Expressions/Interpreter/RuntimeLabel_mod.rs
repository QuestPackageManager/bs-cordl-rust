use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+RuntimeLabel")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "RuntimeLabel", feature = "System+Linq+Expressions+Interpreter+RuntimeLabel")]
    struct RuntimeLabel {
        fields {
            pub Index: i32,
            pub StackDepth: i32,
            pub ContinuationStackDepth: i32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(index: i32, continuationStackDepth: i32, stackDepth: i32) = ".ctor";
        }
    }
}
