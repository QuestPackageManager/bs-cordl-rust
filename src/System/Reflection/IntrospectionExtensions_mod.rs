use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+IntrospectionExtensions")]
cordl_type! {
    #[il2cpp("System.Reflection", "IntrospectionExtensions", feature = "System+Reflection+IntrospectionExtensions")]
    class IntrospectionExtensions: __il::Il2CppObject {
        methods {
            static fn GetTypeInfo(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::TypeInfo>;
        }
    }
}
