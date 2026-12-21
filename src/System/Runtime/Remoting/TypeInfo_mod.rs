use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+TypeInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "TypeInfo", feature = "System+Runtime+Remoting+TypeInfo")]
    class TypeInfo: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::IRemotingTypeInfo,
        }
        fields {
            pub serverType: __il::Gc<__il::Il2CppString>,
            pub serverHierarchy: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub interfacesImplemented: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn CanCastTo(fromType: __il::Gc<crate::System::Type>, o: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
