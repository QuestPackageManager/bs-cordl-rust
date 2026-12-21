use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+ConstructionCallDictionary")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "ConstructionCallDictionary", feature = "System+Runtime+Remoting+Messaging+ConstructionCallDictionary")]
    class ConstructionCallDictionary: crate::System::Runtime::Remoting::Messaging::MessageDictionary {
        methods {
            virtual(21) fn GetMethodProperty(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(message: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>);
            virtual(22) fn SetMethodProperty(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(message: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>) = ".ctor";
        }
    }
}
