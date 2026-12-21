use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+StackGuard")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "StackGuard", feature = "System+Linq+Expressions+StackGuard")]
    class StackGuard: __il::Il2CppObject {
        fields {
            pub _executionStackCount: i32,
        }
        methods {
            ctor fn New();
            inst fn RunOnEmptyStack<T1, T2>(action: __il::Gc<crate::System::Action_2<T1, T2>>, arg1: T1, arg2: T2);
            inst fn RunOnEmptyStackCore<R>(action: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, R>>, state: __il::Gc<__il::Il2CppObject>) -> R;
            inst fn TryEnterOnCurrentStack() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
