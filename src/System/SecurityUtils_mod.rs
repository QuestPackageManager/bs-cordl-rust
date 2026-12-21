use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+SecurityUtils")]
cordl_type! {
    #[il2cpp("System", "SecurityUtils", feature = "System+SecurityUtils")]
    class SecurityUtils: __il::Il2CppObject {
        methods {
            static fn DemandGrantSet(assembly: __il::Gc<crate::System::Reflection::Assembly>);
            static fn DemandReflectionAccess(_cordl_type: __il::Gc<crate::System::Type>);
            static fn GenericArgumentsAreVisible(method: __il::Gc<crate::System::Reflection::MethodInfo>) -> bool;
            static fn HasReflectionPermission(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn MethodInfoInvoke(method: __il::Gc<crate::System::Reflection::MethodInfo>, target: __il::Gc<__il::Il2CppObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn SecureConstructorInvoke_BindingFlags1(_cordl_type: __il::Gc<crate::System::Type>, argTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, allowNonPublic: bool, extraFlags: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppObject> = "SecureConstructorInvoke";
            static fn SecureConstructorInvoke_Type_Il2CppArray_Il2CppArray__cordl_bool0(_cordl_type: __il::Gc<crate::System::Type>, argTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, allowNonPublic: bool) -> __il::Gc<__il::Il2CppObject> = "SecureConstructorInvoke";
            static fn SecureCreateInstance_Il2CppArray2(_cordl_type: __il::Gc<crate::System::Type>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "SecureCreateInstance";
            static fn SecureCreateInstance_Il2CppArray__cordl_bool1(_cordl_type: __il::Gc<crate::System::Type>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, allowNonPublic: bool) -> __il::Gc<__il::Il2CppObject> = "SecureCreateInstance";
            static fn SecureCreateInstance_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "SecureCreateInstance";
        }
    }
}
