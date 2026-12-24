use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphDebugSession")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphDebugSession", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphDebugSession")]
    class RenderGraphDebugSession: __il::Il2CppObject, contract = RenderGraphDebugSession_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _debugDataContainer_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDebugSession_DebugDataContainer>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphDebugSession+DebugDataContainer")]
            pub DebugDataContainer = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDebugSession_DebugDataContainer;
        }
        methods {
            static fn Create<TSession>();
            static fn DeleteExecutionIds(renderGraph: __il::Gc<__il::Il2CppString>, executionIds: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EntityId>>);
            virtual(6) fn Dispose();
            static fn EndSession();
            static fn GetDebugData(renderGraph: __il::Gc<__il::Il2CppString>, executionId: crate::UnityEngine::EntityId) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData>;
            static fn GetExecutions(graphName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugExecutionItem>>>;
            static fn GetRegisteredGraphs() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn InvalidateData();
            ctor fn New();
            inst fn RegisterAllLocallyKnownGraphsAndExecutions();
            inst fn RegisterExecution(graphName: __il::Gc<__il::Il2CppString>, executionId: crate::UnityEngine::EntityId, executionName: __il::Gc<__il::Il2CppString>);
            inst fn RegisterGraph(graphName: __il::Gc<__il::Il2CppString>);
            static fn SetDebugData(renderGraph: __il::Gc<__il::Il2CppString>, executionId: crate::UnityEngine::EntityId, data: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData>);
            inst fn UnregisterGraph(graphName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            static fn add_onDebugDataUpdated(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::EntityId>>);
            static fn add_onRegisteredGraphsChanged(value: __il::Gc<crate::System::Action>);
            static fn get_currentDebugSession() -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDebugSession>;
            inst fn get_debugDataContainer() -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDebugSession_DebugDataContainer>;
            static fn get_hasActiveDebugSession() -> bool;
            abstract(5) fn get_isActive() -> bool;
            static fn remove_onDebugDataUpdated(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::EntityId>>);
            static fn remove_onRegisteredGraphsChanged(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphDebugSession+DebugDataContainer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphDebugSession/DebugDataContainer", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphDebugSession+DebugDataContainer")]
    class RenderGraphDebugSession_DebugDataContainer: __il::Il2CppObject {
        fields {
            pub m_Container: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::EntityId, __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData>>>>>,
        }
        methods {
            inst fn AddExecution(graphName: __il::Gc<__il::Il2CppString>, executionId: crate::UnityEngine::EntityId, executionName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn AddGraph(graphName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Clear();
            inst fn DeleteExecutionIds(renderGraph: __il::Gc<__il::Il2CppString>, executionIds: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EntityId>>);
            inst fn GetDebugData(renderGraph: __il::Gc<__il::Il2CppString>, executionId: crate::UnityEngine::EntityId) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData>;
            inst fn GetExecutions(graphName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugExecutionItem>>>;
            inst fn GetRenderGraphs() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn Invalidate();
            ctor fn New();
            inst fn RemoveGraph(graphName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn SetDebugData(renderGraph: __il::Gc<__il::Il2CppString>, executionId: crate::UnityEngine::EntityId, data: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
