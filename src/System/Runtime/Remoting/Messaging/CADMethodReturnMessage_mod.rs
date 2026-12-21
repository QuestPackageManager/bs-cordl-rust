use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+CADMethodReturnMessage")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "CADMethodReturnMessage", feature = "System+Runtime+Remoting+Messaging+CADMethodReturnMessage")]
    class CADMethodReturnMessage: crate::System::Runtime::Remoting::Messaging::CADMessageBase {
        fields {
            pub _returnValue: __il::Gc<__il::Il2CppObject>,
            pub _exception: __il::Gc<crate::System::Runtime::Remoting::Messaging::CADArgHolder>,
            pub _sig: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
        }
        methods {
            static fn Create(callMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::CADMethodReturnMessage>;
            inst fn GetArgs(args: __il::Gc<crate::System::Collections::ArrayList>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn GetArguments() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn GetException(args: __il::Gc<crate::System::Collections::ArrayList>) -> __il::Gc<crate::System::Exception>;
            inst fn GetReturnValue(args: __il::Gc<crate::System::Collections::ArrayList>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(retMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodReturnMessage>);
            inst fn _ctor(retMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodReturnMessage>) = ".ctor";
            inst fn get_PropertiesCount() -> i32;
        }
    }
}
