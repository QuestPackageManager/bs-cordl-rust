use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlObjectFactoryRegistry")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlObjectFactoryRegistry", feature = "UnityEngine+UIElements+UxmlObjectFactoryRegistry")]
    class UxmlObjectFactoryRegistry: __il::Il2CppObject {
        methods {
            static fn RegisterEngineFactories();
            static fn RegisterFactory(factory: __il::Gc<crate::UnityEngine::UIElements::IBaseUxmlObjectFactory>);
            static fn RegisterUserFactories();
            static fn get_factories() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::IBaseUxmlObjectFactory>>>>>;
        }
    }
}
