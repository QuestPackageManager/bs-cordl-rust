use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputDeviceBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputDeviceBuilder", feature = "UnityEngine+InputSystem+Layouts+InputDeviceBuilder")]
    struct InputDeviceBuilder {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
            pub m_LayoutCacheRef: crate::UnityEngine::InputSystem::Layouts::InputControlLayout_CacheRefInstance,
            pub m_ChildControlOverrides: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>>,
            pub m_StateOffsetToControlMap: __il::Gc<crate::System::Collections::Generic::List_1<u32>>,
            pub m_StringBuilder: __il::Gc<crate::System::Text::StringBuilder>,
        }
        consts {
            kSizeForControlUsingStateFromOtherControl: u32 = 4294967295u32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputDeviceBuilder+RefInstance")]
            pub RefInstance = crate::UnityEngine::InputSystem::Layouts::InputDeviceBuilder_RefInstance;
        }
        methods {
            inst fn AddChildControl(layout: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>, variants: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, haveChildrenUsingStateFromOtherControls: __il::ByRefMut<bool>, controlItem: crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem, childIndex: i32, nameOverride: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn AddChildControlIfMissing(layout: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>, variants: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, haveChildrenUsingStateFromOtherControls: __il::ByRefMut<bool>, controlItem: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>);
            inst fn AddChildControls(layout: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>, variants: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, haveChildrenUsingStateFromOtherControls: __il::ByRefMut<bool>);
            inst fn AddChildren(parent: __il::ByRefMut<crate::UnityEngine::InputSystem::InputDevice_ControlBitRangeNode>, left: crate::UnityEngine::InputSystem::InputDevice_ControlBitRangeNode, right: crate::UnityEngine::InputSystem::InputDevice_ControlBitRangeNode);
            inst fn AddControlToNode(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, controlIndiciesNextFreeIndex: __il::ByRefMut<i32>, nodeIndex: i32);
            static fn AddParentDisplayNameRecursive(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, stringBuilder: __il::Gc<crate::System::Text::StringBuilder>, shortName: bool);
            static fn AddProcessors(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, controlItem: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>, layoutName: __il::Gc<__il::Il2CppString>);
            static fn ApplyUseStateFrom(parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, controlItem: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>, layout: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>);
            inst fn ChildControlOverridePath(parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, controlName: crate::UnityEngine::InputSystem::Utilities::InternedString) -> __il::Gc<__il::Il2CppString>;
            static fn ComputeStateLayout(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>);
            inst fn Dispose();
            inst fn FinalizeControlHierarchy();
            inst fn FinalizeControlHierarchyRecursive(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, controlIndex: i32, allControls: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>, noisy: bool, dontReset: bool, controlIndiciesNextFreeIndex: __il::ByRefMut<i32>);
            static fn FindOrLoadLayout(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>;
            inst fn Finish() -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            inst fn GetBestMidPoint(parent: crate::UnityEngine::InputSystem::InputDevice_ControlBitRangeNode, startOffset: u16) -> u16;
            inst fn GetControlIndex(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> u16;
            inst fn InsertChildControl(layout: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>, variant: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, haveChildrenUsingStateFromOtherControls: __il::ByRefMut<bool>, controlItem: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>) -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn InsertChildControlOverride(parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, controlItem: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>);
            inst fn InsertControlBitRangeNode(parent: __il::ByRefMut<crate::UnityEngine::InputSystem::InputDevice_ControlBitRangeNode>, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, controlIndiciesNextFreeIndex: __il::ByRefMut<i32>, startOffset: u16);
            inst fn InstantiateLayout_InputControlLayout1(layout: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>, variants: crate::UnityEngine::InputSystem::Utilities::InternedString, name: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::InputControl> = "InstantiateLayout";
            inst fn InstantiateLayout_InternedString0(layout: crate::UnityEngine::InputSystem::Utilities::InternedString, variants: crate::UnityEngine::InputSystem::Utilities::InternedString, name: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::InputControl> = "InstantiateLayout";
            static fn Ref() -> crate::UnityEngine::InputSystem::Layouts::InputDeviceBuilder_RefInstance;
            inst fn Reset();
            inst fn SetDisplayName(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, longDisplayNameFromLayout: __il::Gc<__il::Il2CppString>, shortDisplayNameFromLayout: __il::Gc<__il::Il2CppString>, shortName: bool);
            static fn SetFormat(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, controlItem: crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem);
            inst fn Setup(layout: crate::UnityEngine::InputSystem::Utilities::InternedString, variants: crate::UnityEngine::InputSystem::Utilities::InternedString, deviceDescription: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription);
            static fn ShiftChildIndicesInHierarchyOneUp(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, startIndex: i32, exceptControl: __il::Gc<crate::UnityEngine::InputSystem::InputControl>);
            static fn get_instance() -> crate::UnityEngine::InputSystem::Layouts::InputDeviceBuilder as __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputDeviceBuilder>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputDeviceBuilder+RefInstance")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputDeviceBuilder/RefInstance", feature = "UnityEngine+InputSystem+Layouts+InputDeviceBuilder+RefInstance")]
    struct InputDeviceBuilder_RefInstance, default = zeroed {
        implements {
            crate::System::IDisposable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Dispose();
        }
    }
}
