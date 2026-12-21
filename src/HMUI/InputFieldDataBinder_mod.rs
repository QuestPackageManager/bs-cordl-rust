use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+InputFieldDataBinder")]
cordl_type! {
    #[il2cpp("HMUI", "InputFieldDataBinder", feature = "HMUI+InputFieldDataBinder")]
    class InputFieldDataBinder: __il::Il2CppObject {
        fields {
            pub _bindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_4<__il::Gc<crate::UnityEngine::UI::InputField>, __il::Gc<crate::GlobalNamespace::IObservableChange>, __il::Gc<crate::UnityEngine::Events::UnityAction_1<__il::Gc<__il::Il2CppString>>>, __il::Gc<crate::System::Action>>>>>,
        }
        methods {
            inst fn AddBindings<T0, T1>(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_4<__il::Gc<crate::UnityEngine::UI::InputField>, T0, __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, T1>>, __il::Gc<crate::System::Func_2<T1, __il::Gc<__il::Il2CppString>>>>>>>);
            inst fn AddStringBindings<T>(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::UnityEngine::UI::InputField>, T>>>>);
            inst fn ClearBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
