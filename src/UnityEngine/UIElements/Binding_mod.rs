use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Binding")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Binding", feature = "UnityEngine+UIElements+Binding")]
    class Binding: __il::Il2CppObject, contract = Binding_Methods {
        fields {
            pub m_Dirty: bool,
            pub m_UpdateTrigger: crate::UnityEngine::UIElements::BindingUpdateTrigger,
            pub _property_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        consts {
            k_UpdateTriggerTooltip: &'static str = "This informs the binding system of whether the binding object should be updated on every frame, when a change occurs in the source or on every frame if change detection is impossible, and when explicitly marked as dirty.";
        }
        methods {
            inst fn ClearDirty();
            static fn GetGlobalLogLevel() -> crate::UnityEngine::UIElements::BindingLogLevel;
            static fn GetPanelLogLevel(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>) -> crate::UnityEngine::UIElements::BindingLogLevel;
            inst fn MarkDirty();
            ctor fn New();
            virtual(4) fn OnActivated(context: __il::ByRef<crate::UnityEngine::UIElements::BindingActivationContext>);
            virtual(6) fn OnDataSourceChanged(context: __il::ByRef<crate::UnityEngine::UIElements::DataSourceContextChanged>);
            virtual(5) fn OnDeactivated(context: __il::ByRef<crate::UnityEngine::UIElements::BindingActivationContext>);
            static fn ResetPanelLogLevel(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            static fn SetGlobalLogLevel(logLevel: crate::UnityEngine::UIElements::BindingLogLevel);
            static fn SetPanelLogLevel(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>, logLevel: crate::UnityEngine::UIElements::BindingLogLevel);
            inst fn _ctor() = ".ctor";
            inst fn get_isDirty() -> bool;
            inst fn get_updateTrigger() -> crate::UnityEngine::UIElements::BindingUpdateTrigger;
            inst fn set_updateTrigger(value: crate::UnityEngine::UIElements::BindingUpdateTrigger);
        }
    }
}
