use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID", feature = "UnityEngine+InputSystem+HID+HID")]
    class HID: crate::UnityEngine::InputSystem::InputDevice {
        fields {
            pub m_HaveParsedHIDDescriptor: bool,
            pub m_HIDDescriptor: crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptor,
        }
        consts {
            kHIDInterface: &'static str = "HID";
            kHIDNamespace: &'static str = "HID";
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+HID+HID+Button")]
            pub Button = crate::UnityEngine::InputSystem::HID::HID_Button;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HID+GenericDesktop")]
            pub GenericDesktop = crate::UnityEngine::InputSystem::HID::HID_GenericDesktop;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HID+HIDCollectionDescriptor")]
            pub HIDCollectionDescriptor = crate::UnityEngine::InputSystem::HID::HID_HIDCollectionDescriptor;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HID+HIDCollectionType")]
            pub HIDCollectionType = crate::UnityEngine::InputSystem::HID::HID_HIDCollectionType;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HID+HIDDeviceDescriptor")]
            pub HIDDeviceDescriptor = crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptor;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HID+HIDDeviceDescriptorBuilder")]
            pub HIDDeviceDescriptorBuilder = crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptorBuilder;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HID+HIDElementDescriptor")]
            pub HIDElementDescriptor = crate::UnityEngine::InputSystem::HID::HID_HIDElementDescriptor;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HID+HIDElementFlags")]
            pub HIDElementFlags = crate::UnityEngine::InputSystem::HID::HID_HIDElementFlags;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HID+HIDLayoutBuilder")]
            pub HIDLayoutBuilder = crate::UnityEngine::InputSystem::HID::HID_HIDLayoutBuilder;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HID+HIDReportType")]
            pub HIDReportType = crate::UnityEngine::InputSystem::HID::HID_HIDReportType;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HID+Simulation")]
            pub Simulation = crate::UnityEngine::InputSystem::HID::HID_Simulation;
            #[cfg(feature = "UnityEngine+InputSystem+HID+HID+UsagePage")]
            pub UsagePage = crate::UnityEngine::InputSystem::HID::HID_UsagePage;
        }
        methods {
            ctor fn New();
            static fn OnFindLayoutForDevice(description: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription>, matchedLayout: __il::Gc<__il::Il2CppString>, executeDeviceCommand: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputDeviceExecuteCommandDelegate>) -> __il::Gc<__il::Il2CppString>;
            static fn ReadHIDDeviceDescriptor(deviceDescription: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription>, executeCommandDelegate: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputDeviceExecuteCommandDelegate>) -> crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptor;
            static fn UsagePageToString(usagePage: crate::UnityEngine::InputSystem::HID::HID_UsagePage) -> __il::Gc<__il::Il2CppString>;
            static fn UsageToString(usagePage: crate::UnityEngine::InputSystem::HID::HID_UsagePage, usage: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            static fn get_QueryHIDParsedReportDescriptorDeviceCommandType() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            static fn get_QueryHIDReportDescriptorDeviceCommandType() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            static fn get_QueryHIDReportDescriptorSizeDeviceCommandType() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_hidDescriptor() -> crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptor;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID+Button")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID/Button")]
    enum HID_Button: i32 {
        Primary = 1i32,
        Secondary = 2i32,
        Tertiary = 3i32,
        Undefined = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID+GenericDesktop")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID/GenericDesktop")]
    enum HID_GenericDesktop: i32 {
        ApplicationBreak = 165i32,
        ApplicationDebuggerBreak = 166i32,
        AssistiveControl = 10i32,
        ByteCount = 59i32,
        CountedBuffer = 58i32,
        Dial = 55i32,
        DpadDown = 145i32,
        DpadLeft = 147i32,
        DpadRight = 146i32,
        DpadUp = 144i32,
        FeatureNotification = 71i32,
        Gamepad = 5i32,
        HatSwitch = 57i32,
        Joystick = 4i32,
        Keyboard = 6i32,
        Keypad = 7i32,
        MotionWakeup = 60i32,
        Mouse = 2i32,
        MultiAxisController = 8i32,
        Pointer = 1i32,
        ResolutionMultiplier = 72i32,
        Rx = 51i32,
        Ry = 52i32,
        Rz = 53i32,
        Select = 62i32,
        Slider = 54i32,
        Start = 61i32,
        SystemAppMenu = 134i32,
        SystemBreak = 163i32,
        SystemColdRestart = 142i32,
        SystemContextMenu = 132i32,
        SystemControl = 128i32,
        SystemDebuggerBreak = 164i32,
        SystemDisplayBoth = 179i32,
        SystemDisplayDual = 180i32,
        SystemDisplayExternal = 178i32,
        SystemDisplayInternal = 177i32,
        SystemDisplayInvert = 176i32,
        SystemDisplayLCDAutoScale = 183i32,
        SystemDisplaySwapPrimarySecondary = 182i32,
        SystemDisplayToggleIntExt = 181i32,
        SystemDock = 160i32,
        SystemHibernate = 168i32,
        SystemMainMenu = 133i32,
        SystemMenuDown = 141i32,
        SystemMenuExit = 136i32,
        SystemMenuHelp = 135i32,
        SystemMenuLeft = 139i32,
        SystemMenuRight = 138i32,
        SystemMenuSelect = 137i32,
        SystemMenuUp = 140i32,
        SystemPowerDown = 129i32,
        SystemSetup = 162i32,
        SystemSleep = 130i32,
        SystemSpeakerMute = 167i32,
        SystemUndock = 161i32,
        SystemWakeUp = 131i32,
        SystemWarmRestart = 143i32,
        TabletPCControls = 9i32,
        Undefined = 0i32,
        Vbrx = 67i32,
        Vbry = 68i32,
        Vbrz = 69i32,
        Vno = 70i32,
        Vx = 64i32,
        Vy = 65i32,
        Vz = 66i32,
        Wheel = 56i32,
        X = 48i32,
        Y = 49i32,
        Z = 50i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID+HIDCollectionDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID/HIDCollectionDescriptor", feature = "UnityEngine+InputSystem+HID+HID+HIDCollectionDescriptor")]
    struct HID_HIDCollectionDescriptor {
        fields {
            pub _cordl_type: crate::UnityEngine::InputSystem::HID::HID_HIDCollectionType,
            pub usage: i32,
            pub usagePage: crate::UnityEngine::InputSystem::HID::HID_UsagePage,
            pub parent: i32,
            pub childCount: i32,
            pub firstChild: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID+HIDCollectionType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID/HIDCollectionType")]
    enum HID_HIDCollectionType: i32 {
        Application = 1i32,
        Logical = 2i32,
        NamedArray = 4i32,
        Physical = 0i32,
        Report = 3i32,
        UsageModifier = 6i32,
        UsageSwitch = 5i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID+HIDDeviceDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID/HIDDeviceDescriptor", feature = "UnityEngine+InputSystem+HID+HID+HIDDeviceDescriptor")]
    struct HID_HIDDeviceDescriptor {
        fields {
            pub vendorId: i32,
            pub productId: i32,
            pub usage: i32,
            pub usagePage: crate::UnityEngine::InputSystem::HID::HID_UsagePage,
            pub inputReportSize: i32,
            pub outputReportSize: i32,
            pub featureReportSize: i32,
            pub elements: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::HID::HID_HIDElementDescriptor>>,
            pub collections: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::HID::HID_HIDCollectionDescriptor>>,
        }
        methods {
            static fn FromJson(json: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptor;
            inst fn ToJson() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID+HIDDeviceDescriptorBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID/HIDDeviceDescriptorBuilder", feature = "UnityEngine+InputSystem+HID+HID+HIDDeviceDescriptorBuilder")]
    struct HID_HIDDeviceDescriptorBuilder {
        fields {
            pub usagePage: crate::UnityEngine::InputSystem::HID::HID_UsagePage,
            pub usage: i32,
            pub m_CurrentReportId: i32,
            pub m_CurrentReportType: crate::UnityEngine::InputSystem::HID::HID_HIDReportType,
            pub m_CurrentReportOffsetInBits: i32,
            pub m_Elements: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::HID::HID_HIDElementDescriptor>>,
            pub m_Collections: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::HID::HID_HIDCollectionDescriptor>>,
            pub m_InputReportSize: i32,
            pub m_OutputReportSize: i32,
            pub m_FeatureReportSize: i32,
        }
        methods {
            inst fn AddElement_HID_GenericDesktop1(usage: crate::UnityEngine::InputSystem::HID::HID_GenericDesktop, sizeInBits: i32) -> crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptorBuilder = "AddElement";
            inst fn AddElement_HID_UsagePage_i32_0(usagePage: crate::UnityEngine::InputSystem::HID::HID_UsagePage, usage: i32, sizeInBits: i32) -> crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptorBuilder = "AddElement";
            inst fn Finish() -> crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptor;
            inst fn StartReport(reportType: crate::UnityEngine::InputSystem::HID::HID_HIDReportType, reportId: i32) -> crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptorBuilder;
            inst fn WithLogicalMinMax(min: i32, max: i32) -> crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptorBuilder;
            inst fn WithPhysicalMinMax(min: i32, max: i32) -> crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptorBuilder;
            inst fn _ctor_HID_GenericDesktop1(usage: crate::UnityEngine::InputSystem::HID::HID_GenericDesktop) = ".ctor";
            inst fn _ctor_HID_UsagePage_i32_0(usagePage: crate::UnityEngine::InputSystem::HID::HID_UsagePage, usage: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID+HIDElementDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID/HIDElementDescriptor", feature = "UnityEngine+InputSystem+HID+HID+HIDElementDescriptor")]
    struct HID_HIDElementDescriptor {
        fields {
            pub usage: i32,
            pub usagePage: crate::UnityEngine::InputSystem::HID::HID_UsagePage,
            pub unit: i32,
            pub unitExponent: i32,
            pub logicalMin: i32,
            pub logicalMax: i32,
            pub physicalMin: i32,
            pub physicalMax: i32,
            pub reportType: crate::UnityEngine::InputSystem::HID::HID_HIDReportType,
            pub collectionIndex: i32,
            pub reportId: i32,
            pub reportSizeInBits: i32,
            pub reportOffsetInBits: i32,
            pub flags: crate::UnityEngine::InputSystem::HID::HID_HIDElementFlags,
            pub usageMin: crate::System::Nullable_1<i32>,
            pub usageMax: crate::System::Nullable_1<i32>,
        }
        methods {
            inst fn AddChildControls(element: __il::ByRefMut<crate::UnityEngine::InputSystem::HID::HID_HIDElementDescriptor>, controlName: __il::Gc<__il::Il2CppString>, builder: __il::ByRefMut<__il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder>>);
            inst fn DetermineAxisNormalizationParameters() -> __il::Gc<__il::Il2CppString>;
            inst fn DetermineDefaultState() -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            inst fn DetermineDisplayName() -> __il::Gc<__il::Il2CppString>;
            inst fn DetermineFormat() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn DetermineLayout() -> __il::Gc<__il::Il2CppString>;
            inst fn DetermineName() -> __il::Gc<__il::Il2CppString>;
            inst fn DetermineParameters() -> __il::Gc<__il::Il2CppString>;
            inst fn DetermineProcessors() -> __il::Gc<__il::Il2CppString>;
            inst fn DetermineUsages() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Utilities::InternedString>>;
            inst fn Is(usagePage: crate::UnityEngine::InputSystem::HID::HID_UsagePage, usage: i32) -> bool;
            inst fn IsUsableElement() -> bool;
            inst fn get_hasNullState() -> bool;
            inst fn get_hasPreferredState() -> bool;
            inst fn get_isArray() -> bool;
            inst fn get_isConstant() -> bool;
            inst fn get_isNonLinear() -> bool;
            inst fn get_isRelative() -> bool;
            inst fn get_isSigned() -> bool;
            inst fn get_isWrapping() -> bool;
            inst fn get_maxFloatValue() -> f32;
            inst fn get_minFloatValue() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID+HIDElementFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID/HIDElementFlags")]
    enum HID_HIDElementFlags: i32 {
        BufferedBytes = 256i32,
        Constant = 1i32,
        NoPreferred = 32i32,
        NonLinear = 16i32,
        NullState = 64i32,
        Relative = 4i32,
        Variable = 2i32,
        Volatile = 128i32,
        Wrap = 8i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID+HIDLayoutBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID/HIDLayoutBuilder", feature = "UnityEngine+InputSystem+HID+HID+HIDLayoutBuilder")]
    class HID_HIDLayoutBuilder: __il::Il2CppObject {
        fields {
            pub displayName: __il::Gc<__il::Il2CppString>,
            pub hidDescriptor: crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptor,
            pub parentLayout: __il::Gc<__il::Il2CppString>,
            pub deviceType: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn Build() -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID+HIDReportType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID/HIDReportType")]
    enum HID_HIDReportType: i32 {
        Feature = 3i32,
        Input = 1i32,
        Output = 2i32,
        Unknown = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID+Simulation")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID/Simulation")]
    enum HID_Simulation: i32 {
        Accelerator = 196i32,
        Aileron = 176i32,
        AileronTrim = 177i32,
        AirplaneSimulationDevice = 9i32,
        AntiTorqueControl = 178i32,
        AutomobileSimulationDevice = 2i32,
        AutopilotEnable = 179i32,
        Ballast = 204i32,
        BarrelElevation = 202i32,
        BicycleCrank = 205i32,
        BicylcleSimulationDevice = 12i32,
        Brake = 197i32,
        ChaffRelease = 180i32,
        Clutch = 198i32,
        CollectiveControl = 181i32,
        CyclicControl = 34i32,
        CyclicTrim = 35i32,
        DiveBreak = 182i32,
        DivePlane = 203i32,
        ElectronicCountermeasures = 183i32,
        Elevator = 184i32,
        ElevatorTrim = 185i32,
        FlareRelease = 189i32,
        FlightCommunications = 188i32,
        FlightControlStick = 32i32,
        FlightSimulationDevice = 1i32,
        FlightStick = 33i32,
        FlightYoke = 36i32,
        FrontBrake = 207i32,
        HandleBars = 206i32,
        HelicopterSimulationDevice = 10i32,
        LandingGear = 190i32,
        MagicCarpetSimulationDevice = 11i32,
        MotorcycleSimulationDevice = 7i32,
        RearBrake = 208i32,
        Rudder = 186i32,
        SailingSimulationDevice = 6i32,
        Shifter = 199i32,
        SpaceshipSimulationDevice = 4i32,
        SportsSimulationDevice = 8i32,
        Steering = 200i32,
        SubmarineSimulationDevice = 5i32,
        TankSimulationDevice = 3i32,
        Throttle = 187i32,
        ToeBreak = 191i32,
        TrackControl = 37i32,
        Trigger = 192i32,
        TurretDirection = 201i32,
        Undefined = 0i32,
        WeaponsArm = 193i32,
        WeaponsSelect = 194i32,
        WingFlaps = 195i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HID+UsagePage")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HID/UsagePage")]
    enum HID_UsagePage: i32 {
        AlphanumericDisplay = 20i32,
        Arcade = 145i32,
        BarCodeScanner = 140i32,
        Button = 9i32,
        Camera = 144i32,
        Consumer = 12i32,
        Digitizer = 13i32,
        GameControls = 5i32,
        GenericDesktop = 1i32,
        GenericDeviceControls = 6i32,
        Keyboard = 7i32,
        LEDs = 8i32,
        MagneticStripeReader = 142i32,
        MedicalInstruments = 64i32,
        Monitor = 128i32,
        Ordinal = 10i32,
        PID = 15i32,
        Power = 132i32,
        Simulation = 2i32,
        SportControls = 4i32,
        Telephony = 11i32,
        Undefined = 0i32,
        Unicode = 16i32,
        VRControls = 3i32,
        VendorDefined = 65280i32,
    }
}
