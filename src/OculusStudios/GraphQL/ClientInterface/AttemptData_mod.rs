use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+AttemptData")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "AttemptData", feature = "OculusStudios+GraphQL+ClientInterface+AttemptData")]
    class AttemptData: __il::Il2CppObject {
        fields {
            pub started: crate::System::DateTime,
            pub _ended: crate::System::DateTime,
            pub _rawResponseData: __il::Gc<__il::Il2CppString>,
            pub _exception: __il::Gc<crate::System::Exception>,
        }
        methods {
            inst fn FinishAttempt();
            inst fn IsFinished() -> bool;
            ctor fn New();
            inst fn RegisterException(e: __il::Gc<crate::System::Exception>);
            inst fn RegisterRawResponseData(json: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn get_ended() -> crate::System::DateTime;
            inst fn get_exception() -> __il::Gc<crate::System::Exception>;
            inst fn get_rawResponseData() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
