use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataBinding")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBinding", feature = "UnityEngine+UIElements+DataBinding")]
    class DataBinding: crate::UnityEngine::UIElements::Binding {
        implements {
            crate::UnityEngine::UIElements::IDataSourceProvider,
        }
        fields {
            pub m_BindingMode: crate::UnityEngine::UIElements::BindingMode,
            pub m_SourceToUiConverters: __il::Gc<crate::UnityEngine::UIElements::ConverterGroup>,
            pub m_UiToSourceConverters: __il::Gc<crate::UnityEngine::UIElements::ConverterGroup>,
            pub _dataSource_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _dataSourceType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _dataSourcePath_k__BackingField: crate::Unity::Properties::PropertyPath,
        }
        methods {
            inst fn ApplyConverterGroupToSource(group: __il::Gc<crate::UnityEngine::UIElements::ConverterGroup>);
            inst fn ApplyConverterGroupToUI(group: __il::Gc<crate::UnityEngine::UIElements::ConverterGroup>);
            static fn CacheReflectionInfo() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn GetSetValueErrorString<TValue>(returnCode: crate::Unity::Properties::VisitReturnCode, source: __il::Gc<__il::Il2CppObject>, sourcePath: __il::ByRef<crate::Unity::Properties::PropertyPath>, target: __il::Gc<__il::Il2CppObject>, targetPath: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, extractedValueFromSource: TValue) -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn UpdateSource<TValue>(context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>, value: __il::ByRefMut<TValue>) -> crate::UnityEngine::UIElements::BindingResult;
            virtual(9) fn UpdateUI<TValue>(context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>, value: __il::ByRefMut<TValue>) -> crate::UnityEngine::UIElements::BindingResult;
            inst fn get_bindingMode() -> crate::UnityEngine::UIElements::BindingMode;
            inst fn get_dataSource() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_dataSourcePath() -> crate::Unity::Properties::PropertyPath;
            inst fn get_dataSourceType() -> __il::Gc<crate::System::Type>;
            inst fn get_sourceToUiConverters() -> __il::Gc<crate::UnityEngine::UIElements::ConverterGroup>;
            inst fn get_uiToSourceConverters() -> __il::Gc<crate::UnityEngine::UIElements::ConverterGroup>;
            static fn get_updateUIMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn set_bindingMode(value: crate::UnityEngine::UIElements::BindingMode);
            inst fn set_dataSource(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_dataSourcePath(value: crate::Unity::Properties::PropertyPath);
            inst fn set_dataSourceType(value: __il::Gc<crate::System::Type>);
        }
    }
}
