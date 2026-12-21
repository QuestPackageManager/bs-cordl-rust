use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Activator")]
cordl_type! {
    #[il2cpp("System", "Activator", feature = "System+Activator")]
    class Activator: __il::Il2CppObject {
        methods {
            static fn CreateInstance_7<T>() -> T = "CreateInstance";
            static fn CreateInstance_Type4(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
            static fn CreateInstance_Type_BindingFlags_Binder_Il2CppArray_CultureInfo0(_cordl_type: __il::Gc<crate::System::Type>, bindingAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
            static fn CreateInstance_Type_BindingFlags_Binder_Il2CppArray_CultureInfo_Il2CppArray1(_cordl_type: __il::Gc<crate::System::Type>, bindingAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, activationAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
            static fn CreateInstance_Type_Il2CppArray2(_cordl_type: __il::Gc<crate::System::Type>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
            static fn CreateInstance_Type_Il2CppArray_Il2CppArray3(_cordl_type: __il::Gc<crate::System::Type>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, activationAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
            static fn CreateInstance_Type__cordl_bool5(_cordl_type: __il::Gc<crate::System::Type>, nonPublic: bool) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
            static fn CreateInstance_Type__cordl_bool__cordl_bool6(_cordl_type: __il::Gc<crate::System::Type>, nonPublic: bool, wrapExceptions: bool) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
        }
    }
}
