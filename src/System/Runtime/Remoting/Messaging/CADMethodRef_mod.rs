use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+CADMethodRef")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "CADMethodRef", feature = "System+Runtime+Remoting+Messaging+CADMethodRef")]
    class CADMethodRef: __il::Il2CppObject {
        fields {
            pub ctor: bool,
            pub typeName: __il::Gc<__il::Il2CppString>,
            pub methodName: __il::Gc<__il::Il2CppString>,
            pub param_names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub generic_arg_names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn GetTypes(typeArray: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            ctor fn New(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>);
            inst fn Resolve() -> __il::Gc<crate::System::Reflection::MethodBase>;
            inst fn _ctor(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>) = ".ctor";
        }
    }
}
