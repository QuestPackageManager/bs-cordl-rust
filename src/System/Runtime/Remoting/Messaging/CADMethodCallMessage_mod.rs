use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+CADMethodCallMessage")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "CADMethodCallMessage", feature = "System+Runtime+Remoting+Messaging+CADMethodCallMessage")]
    class CADMethodCallMessage: crate::System::Runtime::Remoting::Messaging::CADMessageBase {
        fields {
            pub _uri: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn Create(callMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::CADMethodCallMessage>;
            inst fn GetArgs(args: __il::Gc<crate::System::Collections::ArrayList>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn GetArguments() -> __il::Gc<crate::System::Collections::ArrayList>;
            ctor fn New(callMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>);
            inst fn _ctor(callMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>) = ".ctor";
            inst fn get_PropertiesCount() -> i32;
            inst fn get_Uri() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
