use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindingUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindingUpdater", feature = "UnityEngine+UIElements+BindingUpdater")]
    class BindingUpdater: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+BindingUpdater+CastDataSourceVisitor")]
            pub CastDataSourceVisitor = crate::UnityEngine::UIElements::BindingUpdater_CastDataSourceVisitor;
            #[cfg(feature = "UnityEngine+UIElements+BindingUpdater+UIPathVisitor")]
            pub UIPathVisitor = crate::UnityEngine::UIElements::BindingUpdater_UIPathVisitor;
        }
        methods {
            static fn GetExtractValueErrorString(returnCode: crate::Unity::Properties::VisitReturnCode, target: __il::Gc<__il::Il2CppObject>, path: __il::ByRef<crate::Unity::Properties::PropertyPath>) -> __il::Gc<__il::Il2CppString>;
            static fn GetRootDataSourceError(target: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            static fn GetVisitationErrorString(returnCode: crate::Unity::Properties::VisitReturnCode, context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn ShouldProcessBindingAtStage_Binding0(bindingObject: __il::Gc<crate::UnityEngine::UIElements::Binding>, stage: crate::UnityEngine::UIElements::BindingUpdateStage, versionChanged: bool, dirty: bool) -> bool = "ShouldProcessBindingAtStage";
            inst fn ShouldProcessBindingAtStage_CustomBinding2(customBinding: __il::Gc<crate::UnityEngine::UIElements::CustomBinding>, stage: crate::UnityEngine::UIElements::BindingUpdateStage, versionChanged: bool, dirty: bool) -> bool = "ShouldProcessBindingAtStage";
            static fn ShouldProcessBindingAtStage_DataBinding1(dataBinding: __il::Gc<crate::UnityEngine::UIElements::DataBinding>, stage: crate::UnityEngine::UIElements::BindingUpdateStage, versionChanged: bool, dirty: bool) -> bool = "ShouldProcessBindingAtStage";
            static fn TryUpdateUIWithNonContainer(context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>, binding: __il::Gc<crate::UnityEngine::UIElements::DataBinding>, value: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::UIElements::BindingResult;
            inst fn UpdateDataSource_CustomBinding1(context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>, customBinding: __il::Gc<crate::UnityEngine::UIElements::CustomBinding>) -> crate::UnityEngine::UIElements::BindingResult = "UpdateDataSource";
            inst fn UpdateDataSource_DataBinding0(context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>, dataBinding: __il::Gc<crate::UnityEngine::UIElements::DataBinding>) -> crate::UnityEngine::UIElements::BindingResult = "UpdateDataSource";
            inst fn UpdateSource(context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>, bindingObject: __il::Gc<crate::UnityEngine::UIElements::Binding>) -> crate::UnityEngine::UIElements::BindingResult;
            inst fn UpdateUI_Binding0(context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>, bindingObject: __il::Gc<crate::UnityEngine::UIElements::Binding>) -> crate::UnityEngine::UIElements::BindingResult = "UpdateUI";
            inst fn UpdateUI_CustomBinding2(context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>, customBinding: __il::Gc<crate::UnityEngine::UIElements::CustomBinding>) -> crate::UnityEngine::UIElements::BindingResult = "UpdateUI";
            inst fn UpdateUI_DataBinding1(context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>, dataBinding: __il::Gc<crate::UnityEngine::UIElements::DataBinding>) -> crate::UnityEngine::UIElements::BindingResult = "UpdateUI";
            static fn VisitAtPath<TContainer>(dataBinding: __il::Gc<crate::UnityEngine::UIElements::DataBinding>, direction: crate::UnityEngine::UIElements::BindingUpdateStage, container: __il::ByRefMut<TContainer>, path: __il::ByRef<crate::Unity::Properties::PropertyPath>, context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>) -> crate::System::ValueTuple_4<bool, crate::Unity::Properties::VisitReturnCode, crate::Unity::Properties::VisitReturnCode, crate::UnityEngine::UIElements::BindingResult>;
            static fn VisitRoot(dataBinding: __il::Gc<crate::UnityEngine::UIElements::DataBinding>, container: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>) -> crate::System::ValueTuple_3<bool, crate::Unity::Properties::VisitReturnCode, crate::UnityEngine::UIElements::BindingResult>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindingUpdater+CastDataSourceVisitor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindingUpdater/CastDataSourceVisitor", feature = "UnityEngine+UIElements+BindingUpdater+CastDataSourceVisitor")]
    class BindingUpdater_CastDataSourceVisitor: crate::Unity::Properties::ConcreteTypeVisitor {
        fields {
            pub _Binding_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::DataBinding>,
            pub _bindingContext_k__BackingField: crate::UnityEngine::UIElements::BindingContext,
            pub _result_k__BackingField: crate::UnityEngine::UIElements::BindingResult,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            virtual(5) fn VisitContainer<TContainer>(container: __il::ByRefMut<TContainer>);
            inst fn _ctor() = ".ctor";
            inst fn get_Binding() -> __il::Gc<crate::UnityEngine::UIElements::DataBinding>;
            inst fn get_bindingContext() -> crate::UnityEngine::UIElements::BindingContext;
            inst fn get_result() -> crate::UnityEngine::UIElements::BindingResult;
            inst fn set_Binding(value: __il::Gc<crate::UnityEngine::UIElements::DataBinding>);
            inst fn set_bindingContext(value: crate::UnityEngine::UIElements::BindingContext);
            inst fn set_result(value: crate::UnityEngine::UIElements::BindingResult);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindingUpdater+UIPathVisitor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindingUpdater/UIPathVisitor", feature = "UnityEngine+UIElements+BindingUpdater+UIPathVisitor")]
    class BindingUpdater_UIPathVisitor: crate::Unity::Properties::PathVisitor {
        fields {
            pub _binding_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::DataBinding>,
            pub _direction_k__BackingField: crate::UnityEngine::UIElements::BindingUpdateStage,
            pub _bindingContext_k__BackingField: crate::UnityEngine::UIElements::BindingContext,
            pub _result_k__BackingField: crate::UnityEngine::UIElements::BindingResult,
        }
        methods {
            ctor fn New();
            virtual(6) fn Reset();
            virtual(7) fn VisitPath<TContainer, TValue>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TValue>>, container: __il::ByRefMut<TContainer>, value: __il::ByRefMut<TValue>);
            inst fn _ctor() = ".ctor";
            inst fn get_binding() -> __il::Gc<crate::UnityEngine::UIElements::DataBinding>;
            inst fn get_bindingContext() -> crate::UnityEngine::UIElements::BindingContext;
            inst fn get_direction() -> crate::UnityEngine::UIElements::BindingUpdateStage;
            inst fn get_result() -> crate::UnityEngine::UIElements::BindingResult;
            inst fn set_binding(value: __il::Gc<crate::UnityEngine::UIElements::DataBinding>);
            inst fn set_bindingContext(value: crate::UnityEngine::UIElements::BindingContext);
            inst fn set_direction(value: crate::UnityEngine::UIElements::BindingUpdateStage);
            inst fn set_result(value: crate::UnityEngine::UIElements::BindingResult);
        }
    }
}
