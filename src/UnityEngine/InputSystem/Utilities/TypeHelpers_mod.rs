use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+TypeHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "TypeHelpers", feature = "UnityEngine+InputSystem+Utilities+TypeHelpers")]
    class TypeHelpers: __il::Il2CppObject {
        methods {
            static fn As<TObject>(obj: __il::Gc<__il::Il2CppObject>) -> TObject;
            static fn GetGenericTypeArgumentFromHierarchy(_cordl_type: __il::Gc<crate::System::Type>, genericTypeDefinition: __il::Gc<crate::System::Type>, argumentIndex: i32) -> __il::Gc<crate::System::Type>;
            static fn GetNiceTypeName(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetValueType(member: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Type>;
            static fn IsInt(_cordl_type: crate::System::TypeCode) -> bool;
        }
    }
}
