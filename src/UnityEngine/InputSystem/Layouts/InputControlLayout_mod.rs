use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout")]
    class InputControlLayout: __il::Il2CppObject {
        fields {
            pub m_Name: crate::UnityEngine::InputSystem::Utilities::InternedString,
            pub m_Type: __il::Gc<crate::System::Type>,
            pub m_Variants: crate::UnityEngine::InputSystem::Utilities::InternedString,
            pub m_StateFormat: crate::UnityEngine::InputSystem::Utilities::FourCC,
            pub m_StateSizeInBytes: i32,
            pub m_UpdateBeforeRender: crate::System::Nullable_1<bool>,
            pub m_BaseLayouts: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>,
            pub m_AppliedOverrides: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>,
            pub m_CommonUsages: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Utilities::InternedString>>,
            pub m_Controls: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>>,
            pub m_DisplayName: __il::Gc<__il::Il2CppString>,
            pub m_Description: __il::Gc<__il::Il2CppString>,
            pub m_Flags: crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Flags,
        }
        consts {
            VariantSeparator: &'static str = ";";
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Builder")]
            pub Builder = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder;
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Cache")]
            pub Cache = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Cache;
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+CacheRefInstance")]
            pub CacheRefInstance = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_CacheRefInstance;
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Collection")]
            pub Collection = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Collection;
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+ControlItem")]
            pub ControlItem = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem;
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+ControlItemJson")]
            pub ControlItemJson = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItemJson;
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Flags")]
            pub Flags = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Flags;
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+LayoutJson")]
            pub LayoutJson = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_LayoutJson;
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+LayoutJsonNameAndDescriptorOnly")]
            pub LayoutJsonNameAndDescriptorOnly = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_LayoutJsonNameAndDescriptorOnly;
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+LayoutNotFoundException")]
            pub LayoutNotFoundException = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_LayoutNotFoundException;
        }
        methods {
            static fn AddControlItems(_cordl_type: __il::Gc<crate::System::Type>, controlLayouts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>>, layoutName: __il::Gc<__il::Il2CppString>);
            static fn AddControlItemsFromFields(_cordl_type: __il::Gc<crate::System::Type>, controlLayouts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>>, layoutName: __il::Gc<__il::Il2CppString>);
            static fn AddControlItemsFromMember(member: __il::Gc<crate::System::Reflection::MemberInfo>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlAttribute>>>, controlItems: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>>);
            static fn AddControlItemsFromMembers(members: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MemberInfo>>>, controlItems: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>>, layoutName: __il::Gc<__il::Il2CppString>);
            static fn AddControlItemsFromProperties(_cordl_type: __il::Gc<crate::System::Type>, controlLayouts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>>, layoutName: __il::Gc<__il::Il2CppString>);
            static fn CacheRef() -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_CacheRefInstance;
            static fn CreateControlItemFromMember(member: __il::Gc<crate::System::Reflection::MemberInfo>, attribute: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlAttribute>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem;
            static fn CreateLookupTableForControls(controlItems: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>>, variants: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>>;
            inst fn FindControl(path: crate::UnityEngine::InputSystem::Utilities::InternedString) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>;
            inst fn FindControlIncludingArrayElements(path: __il::Gc<__il::Il2CppString>, arrayIndex: __il::ByRefMut<i32>) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>;
            static fn FromJson(json: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>;
            static fn FromType(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>;
            inst fn GetValueType() -> __il::Gc<crate::System::Type>;
            static fn InferLayoutFromValueType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            inst fn MergeLayout(other: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>);
            ctor fn New(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>);
            static fn ParseHeaderFieldsFromJson(json: __il::Gc<__il::Il2CppString>, name: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::InternedString>, baseLayouts: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>>, deviceMatcher: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher>);
            inst fn ToJson() -> __il::Gc<__il::Il2CppString>;
            static fn VariantsMatch_Il2CppString_Il2CppString1(expected: __il::Gc<__il::Il2CppString>, actual: __il::Gc<__il::Il2CppString>) -> bool = "VariantsMatch";
            static fn VariantsMatch_InternedString_InternedString0(expected: crate::UnityEngine::InputSystem::Utilities::InternedString, actual: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool = "VariantsMatch";
            inst fn _MergeLayout_b__77_0(x: crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem) -> bool = "<MergeLayout>b__77_0";
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            static fn get_DefaultVariant() -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn get_Item(path: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem;
            inst fn get_appliedOverrides() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::Utilities::InternedString>>;
            inst fn get_baseLayouts() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::Utilities::InternedString>>;
            static fn get_cache() -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Cache as __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Cache>;
            inst fn get_canRunInBackground() -> crate::System::Nullable_1<bool>;
            inst fn get_commonUsages() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>;
            inst fn get_controls() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>;
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_hideInUI() -> bool;
            inst fn get_isControlLayout() -> bool;
            inst fn get_isDeviceLayout() -> bool;
            inst fn get_isGenericTypeOfDevice() -> bool;
            inst fn get_isNoisy() -> bool;
            inst fn get_isOverride() -> bool;
            inst fn get_name() -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn get_stateFormat() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_stateSizeInBytes() -> i32;
            inst fn get_type() -> __il::Gc<crate::System::Type>;
            inst fn get_updateBeforeRender() -> bool;
            inst fn get_variants() -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn set_canRunInBackground(value: crate::System::Nullable_1<bool>);
            inst fn set_hideInUI(value: bool);
            inst fn set_isGenericTypeOfDevice(value: bool);
            inst fn set_isNoisy(value: bool);
            inst fn set_isOverride(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+Builder")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/Builder", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Builder")]
    class InputControlLayout_Builder: __il::Il2CppObject {
        fields {
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _displayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _type_k__BackingField: __il::Gc<crate::System::Type>,
            pub _stateFormat_k__BackingField: crate::UnityEngine::InputSystem::Utilities::FourCC,
            pub _stateSizeInBytes_k__BackingField: i32,
            pub m_ExtendsLayout: __il::Gc<__il::Il2CppString>,
            pub _updateBeforeRender_k__BackingField: crate::System::Nullable_1<bool>,
            pub m_ControlCount: i32,
            pub m_Controls: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Builder+ControlBuilder")]
            pub ControlBuilder = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
        }
        methods {
            inst fn AddControl(name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn Build() -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>;
            inst fn Extend(baseLayoutName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder>;
            ctor fn New();
            inst fn WithDisplayName(displayName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder>;
            inst fn WithFormat_FourCC0(format: crate::UnityEngine::InputSystem::Utilities::FourCC) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder> = "WithFormat";
            inst fn WithFormat_Il2CppString1(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder> = "WithFormat";
            inst fn WithName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder>;
            inst fn WithSizeInBytes(sizeInBytes: i32) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder>;
            inst fn WithType<T>() -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder>;
            inst fn _ctor() = ".ctor";
            inst fn get_controls() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>;
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_extendsLayout() -> __il::Gc<__il::Il2CppString>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_stateFormat() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_stateSizeInBytes() -> i32;
            inst fn get_type() -> __il::Gc<crate::System::Type>;
            inst fn get_updateBeforeRender() -> crate::System::Nullable_1<bool>;
            inst fn set_displayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_extendsLayout(value: __il::Gc<__il::Il2CppString>);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_stateFormat(value: crate::UnityEngine::InputSystem::Utilities::FourCC);
            inst fn set_stateSizeInBytes(value: i32);
            inst fn set_type(value: __il::Gc<crate::System::Type>);
            inst fn set_updateBeforeRender(value: crate::System::Nullable_1<bool>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+Builder+ControlBuilder"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/Builder/ControlBuilder", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Builder+ControlBuilder")]
    struct InputControlLayout_Builder_ControlBuilder {
        fields {
            pub builder: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder>,
            pub index: i32,
        }
        methods {
            inst fn AsArrayOfControlsWithSize(arraySize: i32) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn DontReset(value: bool) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn IsNoisy(value: bool) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn IsSynthetic(value: bool) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn UsingStateFrom(path: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn WithBitOffset(bit: u32) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn WithByteOffset(offset: u32) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn WithDefaultState(value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn WithDisplayName(displayName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn WithFormat_FourCC0(format: crate::UnityEngine::InputSystem::Utilities::FourCC) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder = "WithFormat";
            inst fn WithFormat_Il2CppString1(format: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder = "WithFormat";
            inst fn WithLayout(layout: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn WithParameters(parameters: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn WithProcessors(processors: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn WithRange(minValue: f32, maxValue: f32) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn WithSizeInBits(sizeInBits: u32) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder;
            inst fn WithUsages_IEnumerable_1_1(usages: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder = "WithUsages";
            inst fn WithUsages_Il2CppArray0(usages: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Utilities::InternedString>>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder = "WithUsages";
            inst fn WithUsages_Il2CppArray2(usages: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Builder_ControlBuilder = "WithUsages";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+Cache")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/Cache", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Cache")]
    struct InputControlLayout_Cache {
        fields {
            pub table: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::InputSystem::Utilities::InternedString, __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>>>,
        }
        methods {
            inst fn Clear();
            inst fn FindOrLoadLayout(name: __il::Gc<__il::Il2CppString>, throwIfNotFound: bool) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+CacheRefInstance")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/CacheRefInstance", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+CacheRefInstance")]
    struct InputControlLayout_CacheRefInstance {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub valid: bool,
        }
        methods {
            inst fn Dispose();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+Collection")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/Collection", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Collection")]
    struct InputControlLayout_Collection {
        fields {
            pub layoutTypes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::InputSystem::Utilities::InternedString, __il::Gc<crate::System::Type>>>,
            pub layoutStrings: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::InputSystem::Utilities::InternedString, __il::Gc<__il::Il2CppString>>>,
            pub layoutBuilders: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::InputSystem::Utilities::InternedString, __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>>>>>,
            pub baseLayoutTable: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::InputSystem::Utilities::InternedString, crate::UnityEngine::InputSystem::Utilities::InternedString>>,
            pub layoutOverrides: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::InputSystem::Utilities::InternedString, __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Utilities::InternedString>>>>,
            pub layoutOverrideNames: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::UnityEngine::InputSystem::Utilities::InternedString>>,
            pub precompiledLayouts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::InputSystem::Utilities::InternedString, crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Collection_PrecompiledLayout>>,
            pub layoutMatchers: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Collection_LayoutMatcher>>,
        }
        consts {
            kBaseScoreForNonGeneratedLayouts: f32 = 1f32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Collection+LayoutMatcher")]
            pub LayoutMatcher = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Collection_LayoutMatcher;
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Collection+PrecompiledLayout")]
            pub PrecompiledLayout = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Collection_PrecompiledLayout;
        }
        methods {
            inst fn AddMatcher(layout: crate::UnityEngine::InputSystem::Utilities::InternedString, matcher: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher);
            inst fn Allocate();
            inst fn ComputeDistanceInInheritanceHierarchy(firstLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, secondLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, distance: __il::ByRefMut<i32>) -> bool;
            inst fn FindLayoutThatIntroducesControl(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, cache: crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Cache) -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn GetBaseLayoutName(layoutName: crate::UnityEngine::InputSystem::Utilities::InternedString) -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn GetBaseLayouts(layout: crate::UnityEngine::InputSystem::Utilities::InternedString, includeSelf: bool) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::Utilities::InternedString>>;
            inst fn GetControlTypeForLayout(layoutName: crate::UnityEngine::InputSystem::Utilities::InternedString) -> __il::Gc<crate::System::Type>;
            inst fn GetRootLayoutName(layoutName: crate::UnityEngine::InputSystem::Utilities::InternedString) -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn HasLayout(name: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool;
            inst fn IsBasedOn(parentLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, childLayout: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool;
            inst fn IsGeneratedLayout(layout: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool;
            inst fn TryFindLayoutForType(layoutType: __il::Gc<crate::System::Type>) -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn TryFindMatchingLayout(deviceDescription: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription) -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn TryLoadLayout(name: crate::UnityEngine::InputSystem::Utilities::InternedString, table: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::InputSystem::Utilities::InternedString, __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>>>) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>;
            inst fn TryLoadLayoutInternal(name: crate::UnityEngine::InputSystem::Utilities::InternedString) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>;
            inst fn ValueTypeIsAssignableFrom(layoutName: crate::UnityEngine::InputSystem::Utilities::InternedString, valueType: __il::Gc<crate::System::Type>) -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+Collection+LayoutMatcher"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/Collection/LayoutMatcher", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Collection+LayoutMatcher")]
    struct InputControlLayout_Collection_LayoutMatcher {
        fields {
            pub layoutName: crate::UnityEngine::InputSystem::Utilities::InternedString,
            pub deviceMatcher: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+Collection+PrecompiledLayout"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/Collection/PrecompiledLayout", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+Collection+PrecompiledLayout")]
    struct InputControlLayout_Collection_PrecompiledLayout {
        fields {
            pub factoryMethod: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>,
            pub metadata: __il::Gc<__il::Il2CppString>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+ControlItem")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/ControlItem", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+ControlItem")]
    struct InputControlLayout_ControlItem {
        fields {
            pub _name_k__BackingField: crate::UnityEngine::InputSystem::Utilities::InternedString,
            pub _layout_k__BackingField: crate::UnityEngine::InputSystem::Utilities::InternedString,
            pub _variants_k__BackingField: crate::UnityEngine::InputSystem::Utilities::InternedString,
            pub _useStateFrom_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _displayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _shortDisplayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _usages_k__BackingField: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>,
            pub _aliases_k__BackingField: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>,
            pub _parameters_k__BackingField: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::NamedValue>,
            pub _processors_k__BackingField: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::NameAndParameters>,
            pub _offset_k__BackingField: u32,
            pub _bit_k__BackingField: u32,
            pub _sizeInBits_k__BackingField: u32,
            pub _format_k__BackingField: crate::UnityEngine::InputSystem::Utilities::FourCC,
            pub _flags_k__BackingField: crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem_Flags,
            pub _arraySize_k__BackingField: i32,
            pub _defaultState_k__BackingField: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue,
            pub _minValue_k__BackingField: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue,
            pub _maxValue_k__BackingField: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+ControlItem+Flags")]
            pub Flags = crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem_Flags;
        }
        methods {
            inst fn Merge(other: crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem;
            inst fn get_aliases() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>;
            inst fn get_arraySize() -> i32;
            inst fn get_bit() -> u32;
            inst fn get_defaultState() -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_dontReset() -> bool;
            inst fn get_flags() -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem_Flags;
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_isArray() -> bool;
            inst fn get_isFirstDefinedInThisLayout() -> bool;
            inst fn get_isModifyingExistingControl() -> bool;
            inst fn get_isNoisy() -> bool;
            inst fn get_isSynthetic() -> bool;
            inst fn get_layout() -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn get_maxValue() -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            inst fn get_minValue() -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            inst fn get_name() -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn get_offset() -> u32;
            inst fn get_parameters() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::NamedValue>;
            inst fn get_processors() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::NameAndParameters>;
            inst fn get_shortDisplayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_sizeInBits() -> u32;
            inst fn get_usages() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>;
            inst fn get_useStateFrom() -> __il::Gc<__il::Il2CppString>;
            inst fn get_variants() -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn set_aliases(value: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>);
            inst fn set_arraySize(value: i32);
            inst fn set_bit(value: u32);
            inst fn set_defaultState(value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue);
            inst fn set_displayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_dontReset(value: bool);
            inst fn set_flags(value: crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem_Flags);
            inst fn set_format(value: crate::UnityEngine::InputSystem::Utilities::FourCC);
            inst fn set_isFirstDefinedInThisLayout(value: bool);
            inst fn set_isModifyingExistingControl(value: bool);
            inst fn set_isNoisy(value: bool);
            inst fn set_isSynthetic(value: bool);
            inst fn set_layout(value: crate::UnityEngine::InputSystem::Utilities::InternedString);
            inst fn set_maxValue(value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue);
            inst fn set_minValue(value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue);
            inst fn set_name(value: crate::UnityEngine::InputSystem::Utilities::InternedString);
            inst fn set_offset(value: u32);
            inst fn set_parameters(value: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::NamedValue>);
            inst fn set_processors(value: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::NameAndParameters>);
            inst fn set_shortDisplayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_sizeInBits(value: u32);
            inst fn set_usages(value: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>);
            inst fn set_useStateFrom(value: __il::Gc<__il::Il2CppString>);
            inst fn set_variants(value: crate::UnityEngine::InputSystem::Utilities::InternedString);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+ControlItemJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/ControlItemJson", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+ControlItemJson")]
    class InputControlLayout_ControlItemJson: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub layout: __il::Gc<__il::Il2CppString>,
            pub variants: __il::Gc<__il::Il2CppString>,
            pub usage: __il::Gc<__il::Il2CppString>,
            pub alias: __il::Gc<__il::Il2CppString>,
            pub useStateFrom: __il::Gc<__il::Il2CppString>,
            pub offset: u32,
            pub bit: u32,
            pub sizeInBits: u32,
            pub format: __il::Gc<__il::Il2CppString>,
            pub arraySize: i32,
            pub usages: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub aliases: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub parameters: __il::Gc<__il::Il2CppString>,
            pub processors: __il::Gc<__il::Il2CppString>,
            pub displayName: __il::Gc<__il::Il2CppString>,
            pub shortDisplayName: __il::Gc<__il::Il2CppString>,
            pub noisy: bool,
            pub dontReset: bool,
            pub synthetic: bool,
            pub defaultState: __il::Gc<__il::Il2CppString>,
            pub minValue: __il::Gc<__il::Il2CppString>,
            pub maxValue: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn FromControlItems(items: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItemJson>>>;
            ctor fn New();
            inst fn ToLayout() -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+ControlItem+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/ControlItem/Flags")]
    enum InputControlLayout_ControlItem_Flags: i32 {
        DontReset = 16i32,
        IsFirstDefinedInThisLayout = 8i32,
        IsNoisy = 2i32,
        IsSynthetic = 4i32,
        isModifyingExistingControl = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/Flags")]
    enum InputControlLayout_Flags: i32 {
        CanRunInBackground = 8i32,
        CanRunInBackgroundIsSet = 16i32,
        HideInUI = 2i32,
        IsGenericTypeOfDevice = 1i32,
        IsNoisy = 32i32,
        IsOverride = 4i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+LayoutJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/LayoutJson", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+LayoutJson")]
    struct InputControlLayout_LayoutJson {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub extend: __il::Gc<__il::Il2CppString>,
            pub extendMultiple: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub format: __il::Gc<__il::Il2CppString>,
            pub beforeRender: __il::Gc<__il::Il2CppString>,
            pub runInBackground: __il::Gc<__il::Il2CppString>,
            pub commonUsages: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub displayName: __il::Gc<__il::Il2CppString>,
            pub description: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<__il::Il2CppString>,
            pub variant: __il::Gc<__il::Il2CppString>,
            pub isGenericTypeOfDevice: bool,
            pub hideInUI: bool,
            pub controls: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItemJson>>>,
        }
        methods {
            static fn FromLayout(layout: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>) -> crate::UnityEngine::InputSystem::Layouts::InputControlLayout_LayoutJson;
            inst fn ToLayout() -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+LayoutJsonNameAndDescriptorOnly"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/LayoutJsonNameAndDescriptorOnly", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+LayoutJsonNameAndDescriptorOnly")]
    struct InputControlLayout_LayoutJsonNameAndDescriptorOnly {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub extend: __il::Gc<__il::Il2CppString>,
            pub extendMultiple: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub device: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher_MatcherJson,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayout+LayoutNotFoundException"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayout/LayoutNotFoundException", feature = "UnityEngine+InputSystem+Layouts+InputControlLayout+LayoutNotFoundException")]
    class InputControlLayout_LayoutNotFoundException: crate::System::Exception {
        fields {
            pub _layout_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString2(name: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext4(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString2(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext4(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_layout() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
