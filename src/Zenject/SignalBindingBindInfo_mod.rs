use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalBindingBindInfo")]
cordl_type! {
    #[il2cpp("Zenject", "SignalBindingBindInfo", feature = "Zenject+SignalBindingBindInfo")]
    class SignalBindingBindInfo: __il::Il2CppObject {
        fields {
            pub _Identifier_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _SignalType_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(signalType: __il::Gc<crate::System::Type>);
            inst fn _ctor(signalType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Identifier() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_SignalType() -> __il::Gc<crate::System::Type>;
            inst fn set_Identifier(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_SignalType(value: __il::Gc<crate::System::Type>);
        }
    }
}
