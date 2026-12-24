use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRControllerTest")]
cordl_type! {
    #[il2cpp("", "OVRControllerTest", feature = "OVRControllerTest")]
    class OVRControllerTest: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub uiText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub monitors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRControllerTest_BoolMonitor>>>,
            pub data: __il::Gc<crate::System::Text::StringBuilder>,
        }
        types {
            #[cfg(feature = "OVRControllerTest+BoolMonitor")]
            pub BoolMonitor = crate::GlobalNamespace::OVRControllerTest_BoolMonitor;
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRControllerTest+BoolMonitor")]
cordl_type! {
    #[il2cpp("", "OVRControllerTest/BoolMonitor", feature = "OVRControllerTest+BoolMonitor")]
    class OVRControllerTest_BoolMonitor: __il::Il2CppObject {
        fields {
            pub m_name: __il::Gc<__il::Il2CppString>,
            pub m_generator: __il::Gc<crate::GlobalNamespace::OVRControllerTest_BoolMonitor_BoolGenerator>,
            pub m_prevValue: bool,
            pub m_currentValue: bool,
            pub m_currentValueRecentlyChanged: bool,
            pub m_displayTimeout: f32,
            pub m_displayTimer: f32,
        }
        types {
            #[cfg(feature = "OVRControllerTest+BoolMonitor+BoolGenerator")]
            pub BoolGenerator = crate::GlobalNamespace::OVRControllerTest_BoolMonitor_BoolGenerator;
        }
        methods {
            inst fn AppendToStringBuilder(sb: __il::ByRefMut<__il::Gc<crate::System::Text::StringBuilder>>);
            ctor fn New(name: __il::Gc<__il::Il2CppString>, generator: __il::Gc<crate::GlobalNamespace::OVRControllerTest_BoolMonitor_BoolGenerator>, displayTimeout: f32);
            inst fn Update();
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, generator: __il::Gc<crate::GlobalNamespace::OVRControllerTest_BoolMonitor_BoolGenerator>, displayTimeout: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRControllerTest+BoolMonitor+BoolGenerator")]
cordl_type! {
    #[il2cpp("", "OVRControllerTest/BoolMonitor/BoolGenerator", feature = "OVRControllerTest+BoolMonitor+BoolGenerator")]
    class OVRControllerTest_BoolMonitor_BoolGenerator: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
