use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "DebugMessageHandler", feature = "UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler")]
    class DebugMessageHandler: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_UserCallback: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_MessageType, __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_IPayload>>>,
        }
        consts {
            k_Version: i32 = 1i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler+AnalyticsPayload")]
            pub AnalyticsPayload = crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_AnalyticsPayload;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler+DebugDataPayload")]
            pub DebugDataPayload = crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_DebugDataPayload;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler+IPayload")]
            pub IPayload = crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_IPayload;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler+MessageType")]
            pub MessageType = crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_MessageType;
        }
        methods {
            static fn DeserializeMessage(data: __il::Gc<__il::Il2CppArray<u8>>) -> crate::System::ValueTuple_2<crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_MessageType, __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_IPayload>>;
            inst fn InternalCallback(msg: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>);
            ctor fn New();
            inst fn Register(callback: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_MessageType, __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_IPayload>>>);
            inst fn Send(messageType: crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_MessageType, payload: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_IPayload>);
            static fn SerializeMessage(_cordl_type: crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_MessageType, payload: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_IPayload>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn UnregisterAll();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler+AnalyticsPayload"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "DebugMessageHandler/AnalyticsPayload", feature = "UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler+AnalyticsPayload")]
    class DebugMessageHandler_AnalyticsPayload: crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_IPayload, fields_at = 0x14 {
        fields {
            pub graphicsDeviceType: crate::UnityEngine::Rendering::GraphicsDeviceType,
            pub deviceType: crate::UnityEngine::DeviceType,
            pub deviceModel: __il::Gc<__il::Il2CppString>,
            pub gpuVendor: __il::Gc<__il::Il2CppString>,
            pub gpuName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler+DebugDataPayload"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "DebugMessageHandler/DebugDataPayload", feature = "UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler+DebugDataPayload")]
    class DebugMessageHandler_DebugDataPayload: crate::UnityEngine::Rendering::RenderGraphModule::DebugMessageHandler_IPayload {
        fields {
            pub graphName: __il::Gc<__il::Il2CppString>,
            pub executionId: crate::UnityEngine::EntityId,
            pub debugData: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler+IPayload")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "DebugMessageHandler/IPayload", feature = "UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler+IPayload")]
    class DebugMessageHandler_IPayload: __il::Il2CppObject, contract = DebugMessageHandler_IPayload_Methods {
        fields {
            pub version: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isCompatible() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+DebugMessageHandler+MessageType"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "DebugMessageHandler/MessageType")]
    enum DebugMessageHandler_MessageType: u8 {
        Activate = 0u8,
        AnalyticsData = 2u8,
        DebugData = 1u8,
    }
}
