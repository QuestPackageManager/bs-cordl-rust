use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyDebugger")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyDebugger", feature = "Tayx+Graphy+GraphyDebugger")]
    class GraphyDebugger: crate::Tayx::Graphy::Utils::G_Singleton_1<__il::Gc<crate::Tayx::Graphy::GraphyDebugger>>, marker = UnityObject {
        fields {
            pub m_debugPackets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Tayx::Graphy::GraphyDebugger_DebugPacket>>>,
            pub m_fpsMonitor: __il::Gc<crate::Tayx::Graphy::Fps::G_FpsMonitor>,
            pub m_ramMonitor: __il::Gc<crate::Tayx::Graphy::Ram::G_RamMonitor>,
            pub m_audioMonitor: __il::Gc<crate::Tayx::Graphy::Audio::G_AudioMonitor>,
        }
        types {
            #[cfg(feature = "Tayx+Graphy+GraphyDebugger+ConditionEvaluation")]
            pub ConditionEvaluation = crate::Tayx::Graphy::GraphyDebugger_ConditionEvaluation;
            #[cfg(feature = "Tayx+Graphy+GraphyDebugger+DebugComparer")]
            pub DebugComparer = crate::Tayx::Graphy::GraphyDebugger_DebugComparer;
            #[cfg(feature = "Tayx+Graphy+GraphyDebugger+DebugCondition")]
            pub DebugCondition = crate::Tayx::Graphy::GraphyDebugger_DebugCondition;
            #[cfg(feature = "Tayx+Graphy+GraphyDebugger+DebugPacket")]
            pub DebugPacket = crate::Tayx::Graphy::GraphyDebugger_DebugPacket;
            #[cfg(feature = "Tayx+Graphy+GraphyDebugger+DebugVariable")]
            pub DebugVariable = crate::Tayx::Graphy::GraphyDebugger_DebugVariable;
            #[cfg(feature = "Tayx+Graphy+GraphyDebugger+MessageType")]
            pub MessageType = crate::Tayx::Graphy::GraphyDebugger_MessageType;
        }
        methods {
            inst fn AddCallbackToAllDebugPacketWithId(callback: __il::Gc<crate::System::Action>, id: i32);
            inst fn AddCallbackToFirstDebugPacketWithId(callback: __il::Gc<crate::System::Action>, id: i32);
            inst fn AddNewDebugPacket_GraphyDebugger_DebugPacket0(newDebugPacket: __il::Gc<crate::Tayx::Graphy::GraphyDebugger_DebugPacket>) = "AddNewDebugPacket";
            inst fn AddNewDebugPacket_i32_GraphyDebugger_DebugCondition_GraphyDebugger_MessageType_Il2CppString__cordl_bool_Action1(newId: i32, newDebugCondition: crate::Tayx::Graphy::GraphyDebugger_DebugCondition, newMessageType: crate::Tayx::Graphy::GraphyDebugger_MessageType, newMessage: __il::Gc<__il::Il2CppString>, newDebugBreak: bool, newCallback: __il::Gc<crate::System::Action>) = "AddNewDebugPacket";
            inst fn AddNewDebugPacket_i32_GraphyDebugger_DebugCondition_GraphyDebugger_MessageType_Il2CppString__cordl_bool_List_1_3(newId: i32, newDebugCondition: crate::Tayx::Graphy::GraphyDebugger_DebugCondition, newMessageType: crate::Tayx::Graphy::GraphyDebugger_MessageType, newMessage: __il::Gc<__il::Il2CppString>, newDebugBreak: bool, newCallbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Action>>>) = "AddNewDebugPacket";
            inst fn AddNewDebugPacket_i32_List_1_GraphyDebugger_MessageType_Il2CppString__cordl_bool_Action2(newId: i32, newDebugConditions: __il::Gc<crate::System::Collections::Generic::List_1<crate::Tayx::Graphy::GraphyDebugger_DebugCondition>>, newMessageType: crate::Tayx::Graphy::GraphyDebugger_MessageType, newMessage: __il::Gc<__il::Il2CppString>, newDebugBreak: bool, newCallback: __il::Gc<crate::System::Action>) = "AddNewDebugPacket";
            inst fn AddNewDebugPacket_i32_List_1_GraphyDebugger_MessageType_Il2CppString__cordl_bool_List_1_4(newId: i32, newDebugConditions: __il::Gc<crate::System::Collections::Generic::List_1<crate::Tayx::Graphy::GraphyDebugger_DebugCondition>>, newMessageType: crate::Tayx::Graphy::GraphyDebugger_MessageType, newMessage: __il::Gc<__il::Il2CppString>, newDebugBreak: bool, newCallbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Action>>>) = "AddNewDebugPacket";
            inst fn CheckDebugPackets();
            inst fn CheckIfConditionIsMet(debugCondition: crate::Tayx::Graphy::GraphyDebugger_DebugCondition) -> bool;
            inst fn ExecuteOperationsInDebugPacket(debugPacket: __il::Gc<crate::Tayx::Graphy::GraphyDebugger_DebugPacket>);
            inst fn GetAllDebugPacketsWithId(packetId: i32) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Tayx::Graphy::GraphyDebugger_DebugPacket>>>;
            inst fn GetFirstDebugPacketWithId(packetId: i32) -> __il::Gc<crate::Tayx::Graphy::GraphyDebugger_DebugPacket>;
            inst fn GetRequestedValueFromDebugVariable(debugVariable: crate::Tayx::Graphy::GraphyDebugger_DebugVariable) -> f32;
            ctor fn New();
            inst fn RemoveAllDebugPacketsWithId(packetId: i32);
            inst fn RemoveFirstDebugPacketWithId(packetId: i32);
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyDebugger+ConditionEvaluation")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyDebugger/ConditionEvaluation")]
    enum GraphyDebugger_ConditionEvaluation: i32 {
        All_conditions_must_be_met = 0i32,
        Only_one_condition_has_to_be_met = 1i32,
    }
}
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyDebugger+DebugComparer")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyDebugger/DebugComparer")]
    enum GraphyDebugger_DebugComparer: i32 {
        Equals = 2i32,
        Equals_or_greater_than = 3i32,
        Equals_or_less_than = 1i32,
        Greater_than = 4i32,
        Less_than = 0i32,
    }
}
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyDebugger+DebugCondition")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyDebugger/DebugCondition", feature = "Tayx+Graphy+GraphyDebugger+DebugCondition")]
    struct GraphyDebugger_DebugCondition {
        fields {
            pub Variable: crate::Tayx::Graphy::GraphyDebugger_DebugVariable,
            pub Comparer: crate::Tayx::Graphy::GraphyDebugger_DebugComparer,
            pub Value: f32,
        }
    }
}
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyDebugger+DebugPacket")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyDebugger/DebugPacket", feature = "Tayx+Graphy+GraphyDebugger+DebugPacket")]
    class GraphyDebugger_DebugPacket: __il::Il2CppObject {
        fields {
            pub Active: bool,
            pub Id: i32,
            pub ExecuteOnce: bool,
            pub InitSleepTime: f32,
            pub ExecuteSleepTime: f32,
            pub ConditionEvaluation: crate::Tayx::Graphy::GraphyDebugger_ConditionEvaluation,
            pub DebugConditions: __il::Gc<crate::System::Collections::Generic::List_1<crate::Tayx::Graphy::GraphyDebugger_DebugCondition>>,
            pub MessageType: crate::Tayx::Graphy::GraphyDebugger_MessageType,
            pub Message: __il::Gc<__il::Il2CppString>,
            pub TakeScreenshot: bool,
            pub ScreenshotFileName: __il::Gc<__il::Il2CppString>,
            pub DebugBreak: bool,
            pub UnityEvents: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
            pub Callbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Action>>>,
            pub canBeChecked: bool,
            pub executed: bool,
            pub timePassed: f32,
        }
        methods {
            inst fn Executed();
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_Check() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyDebugger+DebugVariable")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyDebugger/DebugVariable")]
    enum GraphyDebugger_DebugVariable: i32 {
        Audio_DB = 7i32,
        Fps = 0i32,
        Fps_Avg = 3i32,
        Fps_Max = 2i32,
        Fps_Min = 1i32,
        Ram_Allocated = 4i32,
        Ram_Mono = 6i32,
        Ram_Reserved = 5i32,
    }
}
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyDebugger+MessageType")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyDebugger/MessageType")]
    enum GraphyDebugger_MessageType: i32 {
        Error = 2i32,
        Log = 0i32,
        Warning = 1i32,
    }
}
