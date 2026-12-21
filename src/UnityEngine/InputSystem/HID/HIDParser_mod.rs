use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HIDParser")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HIDParser", feature = "UnityEngine+InputSystem+HID+HIDParser")]
    class HIDParser: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+InputSystem+HID+HIDParser+HIDItemStateGlobal")]
            pub HIDItemStateGlobal = crate::UnityEngine::InputSystem::HID::HIDParser_HIDItemStateGlobal;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HIDParser+HIDItemStateLocal")]
            pub HIDItemStateLocal = crate::UnityEngine::InputSystem::HID::HIDParser_HIDItemStateLocal;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HIDParser+HIDItemTypeAndTag")]
            pub HIDItemTypeAndTag = crate::UnityEngine::InputSystem::HID::HIDParser_HIDItemTypeAndTag;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HIDParser+HIDReportData")]
            pub HIDReportData = crate::UnityEngine::InputSystem::HID::HIDParser_HIDReportData;
        }
        methods {
            static fn ParseReportDescriptor_Il2CppArray_ByRefMut0(buffer: __il::Gc<__il::Il2CppArray<u8>>, deviceDescriptor: __il::ByRefMut<crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptor>) -> bool = "ParseReportDescriptor";
            static fn ParseReportDescriptor_Il2CppObject_i32_ByRefMut1(bufferPtr: __il::Gc<__il::Il2CppObject>, bufferLength: i32, deviceDescriptor: __il::ByRefMut<crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptor>) -> bool = "ParseReportDescriptor";
            static fn ReadData(itemSize: i32, currentPtr: __il::Gc<__il::Il2CppObject>, endPtr: __il::Gc<__il::Il2CppObject>) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HIDParser+HIDItemStateGlobal")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HIDParser/HIDItemStateGlobal", feature = "UnityEngine+InputSystem+HID+HIDParser+HIDItemStateGlobal")]
    struct HIDParser_HIDItemStateGlobal {
        fields {
            pub usagePage: crate::System::Nullable_1<i32>,
            pub logicalMinimum: crate::System::Nullable_1<i32>,
            pub logicalMaximum: crate::System::Nullable_1<i32>,
            pub physicalMinimum: crate::System::Nullable_1<i32>,
            pub physicalMaximum: crate::System::Nullable_1<i32>,
            pub unitExponent: crate::System::Nullable_1<i32>,
            pub unit: crate::System::Nullable_1<i32>,
            pub reportSize: crate::System::Nullable_1<i32>,
            pub reportCount: crate::System::Nullable_1<i32>,
            pub reportId: crate::System::Nullable_1<i32>,
        }
        methods {
            inst fn GetPhysicalMax() -> i32;
            inst fn GetPhysicalMin() -> i32;
            inst fn GetUsagePage(index: i32, localItemState: __il::ByRefMut<crate::UnityEngine::InputSystem::HID::HIDParser_HIDItemStateLocal>) -> crate::UnityEngine::InputSystem::HID::HID_UsagePage;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HIDParser+HIDItemStateLocal")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HIDParser/HIDItemStateLocal", feature = "UnityEngine+InputSystem+HID+HIDParser+HIDItemStateLocal")]
    struct HIDParser_HIDItemStateLocal {
        fields {
            pub usage: crate::System::Nullable_1<i32>,
            pub usageMinimum: crate::System::Nullable_1<i32>,
            pub usageMaximum: crate::System::Nullable_1<i32>,
            pub designatorIndex: crate::System::Nullable_1<i32>,
            pub designatorMinimum: crate::System::Nullable_1<i32>,
            pub designatorMaximum: crate::System::Nullable_1<i32>,
            pub stringIndex: crate::System::Nullable_1<i32>,
            pub stringMinimum: crate::System::Nullable_1<i32>,
            pub stringMaximum: crate::System::Nullable_1<i32>,
            pub usageList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
        }
        methods {
            inst fn GetUsage(index: i32) -> i32;
            static fn Reset(state: __il::ByRefMut<crate::UnityEngine::InputSystem::HID::HIDParser_HIDItemStateLocal>);
            inst fn SetUsage(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HIDParser+HIDItemTypeAndTag")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HIDParser/HIDItemTypeAndTag")]
    enum HIDParser_HIDItemTypeAndTag: i32 {
        Collection = 160i32,
        Delimiter = 168i32,
        DesignatorIndex = 56i32,
        DesignatorMaximum = 88i32,
        DesignatorMinimum = 72i32,
        EndCollection = 192i32,
        Feature = 176i32,
        Input = 128i32,
        LogicalMaximum = 36i32,
        LogicalMinimum = 20i32,
        Output = 144i32,
        PhysicalMaximum = 68i32,
        PhysicalMinimum = 52i32,
        Pop = 180i32,
        Push = 164i32,
        ReportCount = 148i32,
        ReportID = 132i32,
        ReportSize = 116i32,
        StringIndex = 120i32,
        StringMaximum = 152i32,
        StringMinimum = 136i32,
        Unit = 100i32,
        UnitExponent = 84i32,
        Usage = 8i32,
        UsageMaximum = 40i32,
        UsageMinimum = 24i32,
        UsagePage = 4i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HIDParser+HIDReportData")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HIDParser/HIDReportData", feature = "UnityEngine+InputSystem+HID+HIDParser+HIDReportData")]
    struct HIDParser_HIDReportData {
        fields {
            pub reportId: i32,
            pub reportType: crate::UnityEngine::InputSystem::HID::HID_HIDReportType,
            pub currentBitOffset: i32,
        }
        methods {
            static fn FindOrAddReport(reportId: crate::System::Nullable_1<i32>, reportType: crate::UnityEngine::InputSystem::HID::HID_HIDReportType, reports: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::HID::HIDParser_HIDReportData>>) -> i32;
        }
    }
}
