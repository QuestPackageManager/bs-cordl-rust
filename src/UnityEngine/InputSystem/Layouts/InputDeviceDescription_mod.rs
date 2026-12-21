use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputDeviceDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputDeviceDescription", feature = "UnityEngine+InputSystem+Layouts+InputDeviceDescription")]
    struct InputDeviceDescription {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription>,
        }
        fields {
            pub m_InterfaceName: __il::Gc<__il::Il2CppString>,
            pub m_DeviceClass: __il::Gc<__il::Il2CppString>,
            pub m_Manufacturer: __il::Gc<__il::Il2CppString>,
            pub m_Product: __il::Gc<__il::Il2CppString>,
            pub m_Serial: __il::Gc<__il::Il2CppString>,
            pub m_Version: __il::Gc<__il::Il2CppString>,
            pub m_Capabilities: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputDeviceDescription+DeviceDescriptionJson")]
            pub DeviceDescriptionJson = crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription_DeviceDescriptionJson;
        }
        methods {
            static fn ComparePropertyToDeviceDescriptor(propertyName: __il::Gc<__il::Il2CppString>, propertyValue: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonString, deviceDescriptor: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputDeviceDescription0(other: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription) -> bool = "Equals";
            static fn FromJson(json: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription;
            virtual(2) fn GetHashCode() -> i32;
            inst fn ToJson() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_capabilities() -> __il::Gc<__il::Il2CppString>;
            inst fn get_deviceClass() -> __il::Gc<__il::Il2CppString>;
            inst fn get_empty() -> bool;
            inst fn get_interfaceName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_manufacturer() -> __il::Gc<__il::Il2CppString>;
            inst fn get_product() -> __il::Gc<__il::Il2CppString>;
            inst fn get_serial() -> __il::Gc<__il::Il2CppString>;
            inst fn get_version() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription, right: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription, right: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription) -> bool;
            inst fn set_capabilities(value: __il::Gc<__il::Il2CppString>);
            inst fn set_deviceClass(value: __il::Gc<__il::Il2CppString>);
            inst fn set_interfaceName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_manufacturer(value: __il::Gc<__il::Il2CppString>);
            inst fn set_product(value: __il::Gc<__il::Il2CppString>);
            inst fn set_serial(value: __il::Gc<__il::Il2CppString>);
            inst fn set_version(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputDeviceDescription+DeviceDescriptionJson"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputDeviceDescription/DeviceDescriptionJson", feature = "UnityEngine+InputSystem+Layouts+InputDeviceDescription+DeviceDescriptionJson")]
    struct InputDeviceDescription_DeviceDescriptionJson {
        fields {
            pub interface: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<__il::Il2CppString>,
            pub product: __il::Gc<__il::Il2CppString>,
            pub serial: __il::Gc<__il::Il2CppString>,
            pub version: __il::Gc<__il::Il2CppString>,
            pub manufacturer: __il::Gc<__il::Il2CppString>,
            pub capabilities: __il::Gc<__il::Il2CppString>,
        }
    }
}
