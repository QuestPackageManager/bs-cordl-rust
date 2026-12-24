use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+IRequestWithResultConversion_2")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "IRequestWithResultConversion`2", feature = "OculusStudios+GraphQL+ClientInterface+IRequestWithResultConversion_2")]
    interface IRequestWithResultConversion_2<TBackend, TFrontend>, contract = IRequestWithResultConversion_2_Methods {
        methods {
            virtual(0) fn ConvertResponseModel(backendModel: TBackend) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TFrontend>>;
        }
    }
}
