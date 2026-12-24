use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+IFragmentModel")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "IFragmentModel", feature = "OculusStudios+GraphQL+ClientInterface+IFragmentModel")]
    interface IFragmentModel, contract = IFragmentModel_Methods {
        implements {
            crate::System::ICloneable,
        }
        methods {
            virtual(1) fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn set_TypeName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
