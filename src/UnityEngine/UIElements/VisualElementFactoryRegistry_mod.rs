use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementFactoryRegistry")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementFactoryRegistry", feature = "UnityEngine+UIElements+VisualElementFactoryRegistry")]
    class VisualElementFactoryRegistry: __il::Il2CppObject {
        methods {
            static fn GetMovedUIControlTypeName(_cordl_type: __il::Gc<crate::System::Type>, attr: __il::Gc<crate::UnityEngine::Scripting::APIUpdating::MovedFromAttribute>) -> __il::Gc<__il::Il2CppString>;
            static fn RegisterEngineFactories();
            static fn RegisterFactory(factory: __il::Gc<crate::UnityEngine::UIElements::IUxmlFactory>);
            static fn RegisterUserFactories();
            static fn TryGetValue(fullTypeName: __il::Gc<__il::Il2CppString>, factoryList: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::IUxmlFactory>>>>) -> bool;
            static fn get_factories() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::IUxmlFactory>>>>>;
        }
    }
}
