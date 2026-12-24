use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance", feature = "UnityEngine+Audio+ProcessorInstance")]
    struct ProcessorInstance {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Audio::ProcessorInstance>,
        }
        fields {
            pub Handle: crate::Unity::Audio::Handle,
            pub Header: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+AvailableData")]
            pub AvailableData = crate::UnityEngine::Audio::ProcessorInstance_AvailableData;
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+CreationParameters")]
            pub CreationParameters = crate::UnityEngine::Audio::ProcessorInstance_CreationParameters;
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+IContext")]
            IContext = crate::UnityEngine::Audio::ProcessorInstance_IContext;
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+IControl_1")]
            IControl_1<TRealtime> = crate::UnityEngine::Audio::ProcessorInstance_IControl_1<TRealtime>;
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+IProcessor")]
            IProcessor = crate::UnityEngine::Audio::ProcessorInstance_IProcessor;
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+IRealtime")]
            IRealtime = crate::UnityEngine::Audio::ProcessorInstance_IRealtime;
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+InitializationFlags")]
            pub InitializationFlags = crate::UnityEngine::Audio::ProcessorInstance_InitializationFlags;
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+Message")]
            pub Message = crate::UnityEngine::Audio::ProcessorInstance_Message;
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+MessageStatus")]
            pub MessageStatus = crate::UnityEngine::Audio::ProcessorInstance_MessageStatus;
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+Pipe")]
            pub Pipe = crate::UnityEngine::Audio::ProcessorInstance_Pipe;
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+Response")]
            pub Response = crate::UnityEngine::Audio::ProcessorInstance_Response;
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+UpdateSetting")]
            pub UpdateSetting = crate::UnityEngine::Audio::ProcessorInstance_UpdateSetting;
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+UpdatedDataContext")]
            pub UpdatedDataContext = crate::UnityEngine::Audio::ProcessorInstance_UpdatedDataContext;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ProcessorInstance0(other: crate::UnityEngine::Audio::ProcessorInstance) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(handle: crate::Unity::Audio::Handle, header: __il::Gc<__il::Il2CppObject>) = ".ctor";
            static fn op_Equality(a: crate::UnityEngine::Audio::ProcessorInstance, b: crate::UnityEngine::Audio::ProcessorInstance) -> bool;
            static fn op_Inequality(a: crate::UnityEngine::Audio::ProcessorInstance, b: crate::UnityEngine::Audio::ProcessorInstance) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+AvailableData")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/AvailableData", feature = "UnityEngine+Audio+ProcessorInstance+AvailableData")]
    struct ProcessorInstance_AvailableData {
        fields {
            pub m_CurrentElement: __il::Gc<__il::Il2CppObject>,
            pub m_MoveNextCalled: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Audio+ProcessorInstance+AvailableData+Element")]
            pub Element = crate::UnityEngine::Audio::ProcessorInstance_AvailableData_Element;
        }
        methods {
            inst fn GetEnumerator() -> crate::UnityEngine::Audio::ProcessorInstance_AvailableData;
            inst fn MoveNext() -> bool;
            inst fn _ctor(element: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Current() -> crate::UnityEngine::Audio::ProcessorInstance_AvailableData_Element;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+AvailableData+Element")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/AvailableData/Element", feature = "UnityEngine+Audio+ProcessorInstance+AvailableData+Element")]
    struct ProcessorInstance_AvailableData_Element {
        fields {
            pub TypeHash: i64,
            pub m_Data: __il::Gc<__il::Il2CppObject>,
            pub m_Size: i32,
            pub m_Align: i32,
            pub m_AudioHandle: crate::Unity::Audio::Handle,
            pub m_NextElement: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Next() -> __il::Gc<__il::Il2CppObject>;
            inst fn TryGetData<T>(data: __il::ByRefMut<T>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+CreationParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/CreationParameters", feature = "UnityEngine+Audio+ProcessorInstance+CreationParameters")]
    struct ProcessorInstance_CreationParameters {
        fields {
            pub _controlUpdateSetting_k__BackingField: crate::UnityEngine::Audio::ProcessorInstance_UpdateSetting,
            pub _realtimeUpdateSetting_k__BackingField: crate::UnityEngine::Audio::ProcessorInstance_UpdateSetting,
        }
        methods {
            inst fn BuildInitializationFlags() -> crate::UnityEngine::Audio::ProcessorInstance_InitializationFlags;
            inst fn get_controlUpdateSetting() -> crate::UnityEngine::Audio::ProcessorInstance_UpdateSetting;
            inst fn get_processorUpdateSetting() -> crate::UnityEngine::Audio::ProcessorInstance_UpdateSetting;
            inst fn get_realtimeUpdateSetting() -> crate::UnityEngine::Audio::ProcessorInstance_UpdateSetting;
            inst fn set_controlUpdateSetting(value: crate::UnityEngine::Audio::ProcessorInstance_UpdateSetting);
            inst fn set_processorUpdateSetting(value: crate::UnityEngine::Audio::ProcessorInstance_UpdateSetting);
            inst fn set_realtimeUpdateSetting(value: crate::UnityEngine::Audio::ProcessorInstance_UpdateSetting);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+IContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/IContext", feature = "UnityEngine+Audio+ProcessorInstance+IContext")]
    interface ProcessorInstance_IContext, contract = ProcessorInstance_IContext_Methods {
        methods {
            virtual(0) fn GetAvailableData(handle: crate::Unity::Audio::Handle) -> crate::UnityEngine::Audio::ProcessorInstance_AvailableData;
            virtual(1) fn SendData(handle: crate::Unity::Audio::Handle, data: __il::Gc<__il::Il2CppObject>, _cordl_size: i32, align: i32, typehash: i64) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+IControl_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/IControl`1", feature = "UnityEngine+Audio+ProcessorInstance+IControl_1")]
    interface ProcessorInstance_IControl_1<TRealtime>, contract = ProcessorInstance_IControl_1_Methods {
        methods {
            virtual(0) fn Dispose(context: crate::UnityEngine::Audio::ControlContext, realtime: __il::ByRefMut<TRealtime>);
            virtual(2) fn OnMessage(context: crate::UnityEngine::Audio::ControlContext, pipe: crate::UnityEngine::Audio::ProcessorInstance_Pipe, message: crate::UnityEngine::Audio::ProcessorInstance_Message) -> crate::UnityEngine::Audio::ProcessorInstance_Response;
            virtual(1) fn Update(context: crate::UnityEngine::Audio::ControlContext, pipe: crate::UnityEngine::Audio::ProcessorInstance_Pipe);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+IProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/IProcessor", feature = "UnityEngine+Audio+ProcessorInstance+IProcessor")]
    interface ProcessorInstance_IProcessor, contract = ProcessorInstance_IProcessor_Methods {}
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+IRealtime")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/IRealtime", feature = "UnityEngine+Audio+ProcessorInstance+IRealtime")]
    interface ProcessorInstance_IRealtime, contract = ProcessorInstance_IRealtime_Methods {
        methods {
            virtual(0) fn Update(context: crate::UnityEngine::Audio::ProcessorInstance_UpdatedDataContext, pipe: crate::UnityEngine::Audio::ProcessorInstance_Pipe);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+InitializationFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/InitializationFlags")]
    enum ProcessorInstance_InitializationFlags: u32 {
        UpdateControlAlways = 4u32,
        UpdateControlIfDataIsAvailable = 2u32,
        UpdateProcessorAlways = 16u32,
        UpdateProcessorIfDataIsAvailable = 8u32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+Message")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/Message", feature = "UnityEngine+Audio+ProcessorInstance+Message")]
    struct ProcessorInstance_Message {
        fields {
            pub TypeHash: i64,
            pub Data: __il::Gc<__il::Il2CppObject>,
            pub ManagedHandle: crate::System::IntPtr,
        }
        methods {
            inst fn Get<T>() -> T as __il::ByRefMut<T>;
            inst fn Is<T>() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+MessageStatus")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/MessageStatus")]
    enum ProcessorInstance_MessageStatus: i32 {}
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+Pipe")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/Pipe", feature = "UnityEngine+Audio+ProcessorInstance+Pipe")]
    struct ProcessorInstance_Pipe {
        fields {
            pub Head: __il::Gc<__il::Il2CppObject>,
            pub DualThreadHandle: crate::Unity::Audio::Handle,
        }
        methods {
            inst fn GetAvailableData<TAudioContext>(context: TAudioContext) -> crate::UnityEngine::Audio::ProcessorInstance_AvailableData;
            inst fn SendData<TAudioContext, T>(context: TAudioContext, data: __il::ByRef<T>) -> bool;
            inst fn _ctor(dualThreadHandle: crate::Unity::Audio::Handle, head: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+Response")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/Response")]
    enum ProcessorInstance_Response: i32 {
        Handled = 1i32,
        Unhandled = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+UpdateSetting")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/UpdateSetting")]
    enum ProcessorInstance_UpdateSetting: i32 {
        Default = 0i32,
        NeverUpdate = 1i32,
        UpdateAlways = 3i32,
        UpdateIfDataIsAvailable = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorInstance+UpdatedDataContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorInstance/UpdatedDataContext", feature = "UnityEngine+Audio+ProcessorInstance+UpdatedDataContext")]
    struct ProcessorInstance_UpdatedDataContext {
        implements {
            crate::UnityEngine::Audio::ProcessorInstance_IContext,
        }
        fields {
            pub Access: crate::UnityEngine::Audio::RealtimeAccess,
        }
        methods {
            inst fn UnityEngine_Audio_ProcessorInstance_IContext_GetAvailableData(handle: crate::Unity::Audio::Handle) -> crate::UnityEngine::Audio::ProcessorInstance_AvailableData = "UnityEngine.Audio.ProcessorInstance.IContext.GetAvailableData";
            inst fn UnityEngine_Audio_ProcessorInstance_IContext_SendData(handle: crate::Unity::Audio::Handle, data: __il::Gc<__il::Il2CppObject>, _cordl_size: i32, align: i32, typehash: i64) -> bool = "UnityEngine.Audio.ProcessorInstance.IContext.SendData";
            inst fn _ctor(access: __il::ByRef<crate::UnityEngine::Audio::RealtimeAccess>) = ".ctor";
        }
    }
}
