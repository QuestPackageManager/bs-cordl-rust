use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalDeclarationBindInfo")]
cordl_type! {
    #[il2cpp("Zenject", "SignalDeclarationBindInfo", feature = "Zenject+SignalDeclarationBindInfo")]
    class SignalDeclarationBindInfo: __il::Il2CppObject {
        fields {
            pub _Identifier_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _SignalType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _RunAsync_k__BackingField: bool,
            pub _TickPriority_k__BackingField: i32,
            pub _MissingHandlerResponse_k__BackingField: crate::Zenject::SignalMissingHandlerResponses,
        }
        methods {
            ctor fn New(signalType: __il::Gc<crate::System::Type>);
            inst fn _ctor(signalType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Identifier() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_MissingHandlerResponse() -> crate::Zenject::SignalMissingHandlerResponses;
            inst fn get_RunAsync() -> bool;
            inst fn get_SignalType() -> __il::Gc<crate::System::Type>;
            inst fn get_TickPriority() -> i32;
            inst fn set_Identifier(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_MissingHandlerResponse(value: crate::Zenject::SignalMissingHandlerResponses);
            inst fn set_RunAsync(value: bool);
            inst fn set_SignalType(value: __il::Gc<crate::System::Type>);
            inst fn set_TickPriority(value: i32);
        }
    }
}
