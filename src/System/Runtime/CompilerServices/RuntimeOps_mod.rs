use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+RuntimeOps")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "RuntimeOps", feature = "System+Runtime+CompilerServices+RuntimeOps")]
    class RuntimeOps: __il::Il2CppObject {
        methods {
            static fn ExpandoCheckVersion(expando: __il::Gc<crate::System::Dynamic::ExpandoObject>, version: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn ExpandoPromoteClass(expando: __il::Gc<crate::System::Dynamic::ExpandoObject>, oldClass: __il::Gc<__il::Il2CppObject>, newClass: __il::Gc<__il::Il2CppObject>);
            static fn ExpandoTryDeleteValue(expando: __il::Gc<crate::System::Dynamic::ExpandoObject>, indexClass: __il::Gc<__il::Il2CppObject>, index: i32, name: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> bool;
            static fn ExpandoTryGetValue(expando: __il::Gc<crate::System::Dynamic::ExpandoObject>, indexClass: __il::Gc<__il::Il2CppObject>, index: i32, name: __il::Gc<__il::Il2CppString>, ignoreCase: bool, value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            static fn ExpandoTrySetValue(expando: __il::Gc<crate::System::Dynamic::ExpandoObject>, indexClass: __il::Gc<__il::Il2CppObject>, index: i32, value: __il::Gc<__il::Il2CppObject>, name: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
