use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI", feature = "UnityEngine+Rendering+DebugUI")]
    class DebugUI: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+BitField")]
            pub BitField = crate::UnityEngine::Rendering::DebugUI_BitField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+BoolField")]
            pub BoolField = crate::UnityEngine::Rendering::DebugUI_BoolField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Button")]
            pub Button = crate::UnityEngine::Rendering::DebugUI_Button;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+CameraSelector")]
            pub CameraSelector = crate::UnityEngine::Rendering::DebugUI_CameraSelector;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+ColorField")]
            pub ColorField = crate::UnityEngine::Rendering::DebugUI_ColorField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Container")]
            pub Container = crate::UnityEngine::Rendering::DebugUI_Container;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+EnumField")]
            pub EnumField = crate::UnityEngine::Rendering::DebugUI_EnumField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+EnumField_1")]
            pub EnumField_1<T> = crate::UnityEngine::Rendering::DebugUI_EnumField_1<T>;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Field_1")]
            pub Field_1<T> = crate::UnityEngine::Rendering::DebugUI_Field_1<T>;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Flags")]
            pub Flags = crate::UnityEngine::Rendering::DebugUI_Flags;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+FloatField")]
            pub FloatField = crate::UnityEngine::Rendering::DebugUI_FloatField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Foldout")]
            pub Foldout = crate::UnityEngine::Rendering::DebugUI_Foldout;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+HBox")]
            pub HBox = crate::UnityEngine::Rendering::DebugUI_HBox;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+HistoryBoolField")]
            pub HistoryBoolField = crate::UnityEngine::Rendering::DebugUI_HistoryBoolField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+HistoryEnumField")]
            pub HistoryEnumField = crate::UnityEngine::Rendering::DebugUI_HistoryEnumField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+IContainer")]
            IContainer = crate::UnityEngine::Rendering::DebugUI_IContainer;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+IValueField")]
            IValueField = crate::UnityEngine::Rendering::DebugUI_IValueField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+IntField")]
            pub IntField = crate::UnityEngine::Rendering::DebugUI_IntField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+MaskField")]
            pub MaskField = crate::UnityEngine::Rendering::DebugUI_MaskField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+MessageBox")]
            pub MessageBox = crate::UnityEngine::Rendering::DebugUI_MessageBox;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+ObjectField")]
            pub ObjectField = crate::UnityEngine::Rendering::DebugUI_ObjectField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+ObjectListField")]
            pub ObjectListField = crate::UnityEngine::Rendering::DebugUI_ObjectListField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+ObjectPopupField")]
            pub ObjectPopupField = crate::UnityEngine::Rendering::DebugUI_ObjectPopupField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Panel")]
            pub Panel = crate::UnityEngine::Rendering::DebugUI_Panel;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+ProgressBarValue")]
            pub ProgressBarValue = crate::UnityEngine::Rendering::DebugUI_ProgressBarValue;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+RenderingLayerField")]
            pub RenderingLayerField = crate::UnityEngine::Rendering::DebugUI_RenderingLayerField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+RuntimeDebugShadersMessageBox")]
            pub RuntimeDebugShadersMessageBox = crate::UnityEngine::Rendering::DebugUI_RuntimeDebugShadersMessageBox;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Table")]
            pub Table = crate::UnityEngine::Rendering::DebugUI_Table;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+UIntField")]
            pub UIntField = crate::UnityEngine::Rendering::DebugUI_UIntField;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+VBox")]
            pub VBox = crate::UnityEngine::Rendering::DebugUI_VBox;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Value")]
            pub Value = crate::UnityEngine::Rendering::DebugUI_Value;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+ValueTuple")]
            pub ValueTuple = crate::UnityEngine::Rendering::DebugUI_ValueTuple;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Vector2Field")]
            pub Vector2Field = crate::UnityEngine::Rendering::DebugUI_Vector2Field;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Vector3Field")]
            pub Vector3Field = crate::UnityEngine::Rendering::DebugUI_Vector3Field;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Vector4Field")]
            pub Vector4Field = crate::UnityEngine::Rendering::DebugUI_Vector4Field;
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Widget")]
            pub Widget = crate::UnityEngine::Rendering::DebugUI_Widget;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+BitField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/BitField", feature = "UnityEngine+Rendering+DebugUI+BitField")]
    class DebugUI_BitField: crate::UnityEngine::Rendering::DebugUI_EnumField_1<__il::Gc<crate::System::Enum>> {
        fields {
            pub m_EnumType: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_enumType() -> __il::Gc<crate::System::Type>;
            inst fn set_enumType(value: __il::Gc<crate::System::Type>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+BoolField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/BoolField", feature = "UnityEngine+Rendering+DebugUI+BoolField")]
    class DebugUI_BoolField: crate::UnityEngine::Rendering::DebugUI_Field_1<bool> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Button")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Button", feature = "UnityEngine+Rendering+DebugUI+Button")]
    class DebugUI_Button: crate::UnityEngine::Rendering::DebugUI_Widget {
        fields {
            pub _action_k__BackingField: __il::Gc<crate::System::Action>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_action() -> __il::Gc<crate::System::Action>;
            inst fn set_action(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+CameraSelector")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/CameraSelector", feature = "UnityEngine+Rendering+DebugUI+CameraSelector")]
    class DebugUI_CameraSelector: crate::UnityEngine::Rendering::DebugUI_ObjectPopupField {
        fields {
            pub m_CamerasArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>,
            pub m_Cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>,
        }
        methods {
            ctor fn New();
            inst fn __ctor_b__0_0() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Object>>> = "<.ctor>b__0_0";
            inst fn _ctor() = ".ctor";
            inst fn get_cameras() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Camera>>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+ColorField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/ColorField", feature = "UnityEngine+Rendering+DebugUI+ColorField")]
    class DebugUI_ColorField: crate::UnityEngine::Rendering::DebugUI_Field_1<crate::UnityEngine::Color> {
        fields {
            pub hdr: bool,
            pub showAlpha: bool,
            pub showPicker: bool,
            pub incStep: f32,
            pub incStepMult: f32,
            pub decimals: i32,
        }
        methods {
            ctor fn New();
            virtual(15) fn ValidateValue(value: crate::UnityEngine::Color) -> crate::UnityEngine::Color;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Container")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Container", feature = "UnityEngine+Rendering+DebugUI+Container")]
    class DebugUI_Container: crate::UnityEngine::Rendering::DebugUI_Widget {
        implements {
            crate::UnityEngine::Rendering::DebugUI_IContainer,
        }
        fields {
            pub _children_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>,
        }
        consts {
            k_IDToken: &'static str = "#";
        }
        methods {
            virtual(11) fn GenerateQueryPath();
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_Il2CppString1(id: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_ObservableList_1_2(displayName: __il::Gc<__il::Il2CppString>, children: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>);
            virtual(16) fn OnItemAdded(sender: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>, e: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventArgs_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>);
            virtual(17) fn OnItemRemoved(sender: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>, e: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventArgs_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(id: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_ObservableList_1_2(displayName: __il::Gc<__il::Il2CppString>, children: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>) = ".ctor";
            inst fn get_children() -> __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>;
            inst fn get_hideDisplayName() -> bool;
            virtual(4) fn get_panel() -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>;
            inst fn set_children(value: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>);
            virtual(5) fn set_panel(value: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+EnumField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/EnumField", feature = "UnityEngine+Rendering+DebugUI+EnumField")]
    class DebugUI_EnumField: crate::UnityEngine::Rendering::DebugUI_EnumField_1<i32> {
        fields {
            pub quickSeparators: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_Indexes: __il::Gc<__il::Il2CppArray<i32>>,
            pub _getIndex_k__BackingField: __il::Gc<crate::System::Func_1<i32>>,
            pub _setIndex_k__BackingField: __il::Gc<crate::System::Action_1<i32>>,
        }
        methods {
            inst fn InitQuickSeparators();
            ctor fn New();
            virtual(16) fn SetValue(value: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_currentIndex() -> i32;
            inst fn get_getIndex() -> __il::Gc<crate::System::Func_1<i32>>;
            inst fn get_indexes() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_setIndex() -> __il::Gc<crate::System::Action_1<i32>>;
            inst fn set_autoEnum(value: __il::Gc<crate::System::Type>);
            inst fn set_currentIndex(value: i32);
            inst fn set_getIndex(value: __il::Gc<crate::System::Func_1<i32>>);
            inst fn set_setIndex(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+EnumField_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/EnumField`1", feature = "UnityEngine+Rendering+DebugUI+EnumField_1")]
    class DebugUI_EnumField_1<T>: crate::UnityEngine::Rendering::DebugUI_Field_1<T>, contract = DebugUI_EnumField_1_Methods {
        fields {
            pub enumNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUIContent>>>,
            pub m_EnumValues: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            inst fn AutoFillFromType(enumType: __il::Gc<crate::System::Type>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_enumValues() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn set_enumValues(value: __il::Gc<__il::Il2CppArray<i32>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Field_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Field`1", feature = "UnityEngine+Rendering+DebugUI+Field_1")]
    class DebugUI_Field_1<T>: crate::UnityEngine::Rendering::DebugUI_Widget, contract = DebugUI_Field_1_Methods {
        implements {
            crate::UnityEngine::Rendering::DebugUI_IValueField,
        }
        fields {
            pub _getter_k__BackingField: __il::Gc<crate::System::Func_1<T>>,
            pub _setter_k__BackingField: __il::Gc<crate::System::Action_1<T>>,
            pub onValueChanged: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Field_1<T>>, T>>,
        }
        methods {
            inst fn GetValue() -> T;
            ctor fn New();
            inst fn SetValue_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "SetValue";
            virtual(16) fn SetValue_T1(value: T) = "SetValue";
            inst fn UnityEngine_Rendering_DebugUI_IValueField_GetValue() -> __il::Gc<__il::Il2CppObject> = "UnityEngine.Rendering.DebugUI.IValueField.GetValue";
            inst fn UnityEngine_Rendering_DebugUI_IValueField_ValidateValue(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "UnityEngine.Rendering.DebugUI.IValueField.ValidateValue";
            virtual(15) fn ValidateValue(value: T) -> T;
            inst fn _ctor() = ".ctor";
            inst fn get_getter() -> __il::Gc<crate::System::Func_1<T>>;
            inst fn get_setter() -> __il::Gc<crate::System::Action_1<T>>;
            inst fn set_getter(value: __il::Gc<crate::System::Func_1<T>>);
            inst fn set_setter(value: __il::Gc<crate::System::Action_1<T>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Flags")]
    enum DebugUI_Flags: i32 {
        EditorForceUpdate = 8i32,
        EditorOnly = 2i32,
        FrequentlyUsed = 16i32,
        None = 0i32,
        RuntimeOnly = 4i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+FloatField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/FloatField", feature = "UnityEngine+Rendering+DebugUI+FloatField")]
    class DebugUI_FloatField: crate::UnityEngine::Rendering::DebugUI_Field_1<f32> {
        fields {
            pub min: __il::Gc<crate::System::Func_1<f32>>,
            pub max: __il::Gc<crate::System::Func_1<f32>>,
            pub incStep: f32,
            pub incStepMult: f32,
            pub decimals: i32,
        }
        methods {
            ctor fn New();
            virtual(15) fn ValidateValue(value: f32) -> f32;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Foldout")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Foldout", feature = "UnityEngine+Rendering+DebugUI+Foldout")]
    class DebugUI_Foldout: crate::UnityEngine::Rendering::DebugUI_Container {
        implements {
            crate::UnityEngine::Rendering::DebugUI_IValueField,
        }
        fields {
            pub _opened_k__BackingField: bool,
            pub isHeader: bool,
            pub contextMenuItems: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::DebugUI_Foldout_ContextMenuItem>>,
            pub _documentationUrl_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub m_Dirty: bool,
            pub m_ColumnLabels: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_ColumnTooltips: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_RowContents: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GUIContent>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Foldout+ContextMenuItem")]
            pub ContextMenuItem = crate::UnityEngine::Rendering::DebugUI_Foldout_ContextMenuItem;
        }
        methods {
            inst fn GetValue() -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString_ObservableList_1_Il2CppArray_Il2CppArray1(displayName: __il::Gc<__il::Il2CppString>, children: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>, columnLabels: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, columnTooltips: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn SetValue_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "SetValue";
            inst fn SetValue__cordl_bool1(value: bool) = "SetValue";
            inst fn UnityEngine_Rendering_DebugUI_IValueField_GetValue() -> __il::Gc<__il::Il2CppObject> = "UnityEngine.Rendering.DebugUI.IValueField.GetValue";
            inst fn ValidateValue(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_ObservableList_1_Il2CppArray_Il2CppArray1(displayName: __il::Gc<__il::Il2CppString>, children: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>, columnLabels: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, columnTooltips: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_columnLabels() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_columnTooltips() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_documentationUrl() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isReadOnly() -> bool;
            inst fn get_opened() -> bool;
            inst fn get_rowContents() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GUIContent>>>;
            inst fn set_columnLabels(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn set_columnTooltips(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn set_documentationUrl(value: __il::Gc<__il::Il2CppString>);
            inst fn set_opened(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Foldout+ContextMenuItem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Foldout/ContextMenuItem", feature = "UnityEngine+Rendering+DebugUI+Foldout+ContextMenuItem")]
    struct DebugUI_Foldout_ContextMenuItem {
        fields {
            pub displayName: __il::Gc<__il::Il2CppString>,
            pub action: __il::Gc<crate::System::Action>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+HBox")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/HBox", feature = "UnityEngine+Rendering+DebugUI+HBox")]
    class DebugUI_HBox: crate::UnityEngine::Rendering::DebugUI_Container {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+HistoryBoolField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/HistoryBoolField", feature = "UnityEngine+Rendering+DebugUI+HistoryBoolField")]
    class DebugUI_HistoryBoolField: crate::UnityEngine::Rendering::DebugUI_BoolField {
        fields {
            pub _historyGetter_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Func_1<bool>>>>,
        }
        methods {
            inst fn GetHistoryValue(historyIndex: i32) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_historyDepth() -> i32;
            inst fn get_historyGetter() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Func_1<bool>>>>;
            inst fn set_historyGetter(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Func_1<bool>>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+HistoryEnumField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/HistoryEnumField", feature = "UnityEngine+Rendering+DebugUI+HistoryEnumField")]
    class DebugUI_HistoryEnumField: crate::UnityEngine::Rendering::DebugUI_EnumField {
        fields {
            pub _historyIndexGetter_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Func_1<i32>>>>,
        }
        methods {
            inst fn GetHistoryValue(historyIndex: i32) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_historyDepth() -> i32;
            inst fn get_historyIndexGetter() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Func_1<i32>>>>;
            inst fn set_historyIndexGetter(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Func_1<i32>>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+IContainer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/IContainer", feature = "UnityEngine+Rendering+DebugUI+IContainer")]
    interface DebugUI_IContainer, contract = DebugUI_IContainer_Methods {
        methods {
            virtual(0) fn get_children() -> __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>;
            virtual(1) fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn get_queryPath() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn set_displayName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+IValueField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/IValueField", feature = "UnityEngine+Rendering+DebugUI+IValueField")]
    interface DebugUI_IValueField, contract = DebugUI_IValueField_Methods {
        methods {
            virtual(0) fn GetValue() -> __il::Gc<__il::Il2CppObject>;
            virtual(1) fn SetValue(value: __il::Gc<__il::Il2CppObject>);
            virtual(2) fn ValidateValue(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+IntField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/IntField", feature = "UnityEngine+Rendering+DebugUI+IntField")]
    class DebugUI_IntField: crate::UnityEngine::Rendering::DebugUI_Field_1<i32> {
        fields {
            pub min: __il::Gc<crate::System::Func_1<i32>>,
            pub max: __il::Gc<crate::System::Func_1<i32>>,
            pub incStep: i32,
            pub intStepMult: i32,
        }
        methods {
            ctor fn New();
            virtual(15) fn ValidateValue(value: i32) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+MaskField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/MaskField", feature = "UnityEngine+Rendering+DebugUI+MaskField")]
    class DebugUI_MaskField: crate::UnityEngine::Rendering::DebugUI_EnumField_1<u32> {
        methods {
            inst fn Fill(names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            ctor fn New();
            virtual(16) fn SetValue(value: u32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+MessageBox")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/MessageBox", feature = "UnityEngine+Rendering+DebugUI+MessageBox")]
    class DebugUI_MessageBox: crate::UnityEngine::Rendering::DebugUI_Widget {
        fields {
            pub style: crate::UnityEngine::Rendering::DebugUI_MessageBox_Style,
            pub messageCallback: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppString>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+MessageBox+Style")]
            pub Style = crate::UnityEngine::Rendering::DebugUI_MessageBox_Style;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+MessageBox+Style")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/MessageBox/Style")]
    enum DebugUI_MessageBox_Style: i32 {
        Error = 2i32,
        Info = 0i32,
        Warning = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+ObjectField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/ObjectField", feature = "UnityEngine+Rendering+DebugUI+ObjectField")]
    class DebugUI_ObjectField: crate::UnityEngine::Rendering::DebugUI_Field_1<__il::Gc<crate::UnityEngine::Object>> {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+ObjectListField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/ObjectListField", feature = "UnityEngine+Rendering+DebugUI+ObjectListField")]
    class DebugUI_ObjectListField: crate::UnityEngine::Rendering::DebugUI_Field_1<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>> {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+ObjectPopupField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/ObjectPopupField", feature = "UnityEngine+Rendering+DebugUI+ObjectPopupField")]
    class DebugUI_ObjectPopupField: crate::UnityEngine::Rendering::DebugUI_Field_1<__il::Gc<crate::UnityEngine::Object>> {
        fields {
            pub _getObjects_k__BackingField: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Object>>>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_getObjects() -> __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Object>>>>>;
            inst fn set_getObjects(value: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Object>>>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Panel")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Panel", feature = "UnityEngine+Rendering+DebugUI+Panel")]
    class DebugUI_Panel: __il::Il2CppObject {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>>,
            crate::UnityEngine::Rendering::DebugUI_IContainer,
        }
        fields {
            pub _flags_k__BackingField: crate::UnityEngine::Rendering::DebugUI_Flags,
            pub _displayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _groupIndex_k__BackingField: i32,
            pub _children_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>,
            pub onSetDirty: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>>>,
        }
        methods {
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            virtual(9) fn OnItemAdded(sender: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>, e: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventArgs_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>);
            virtual(10) fn OnItemRemoved(sender: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>, e: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventArgs_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>);
            inst fn SetDirty();
            inst fn System_IComparable_UnityEngine_Rendering_DebugUI_Panel__CompareTo(other: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>) -> i32 = "System.IComparable<UnityEngine.Rendering.DebugUI.Panel>.CompareTo";
            inst fn _ctor() = ".ctor";
            inst fn add_onSetDirty(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>>>);
            inst fn get_children() -> __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>;
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_editorForceUpdate() -> bool;
            inst fn get_flags() -> crate::UnityEngine::Rendering::DebugUI_Flags;
            inst fn get_groupIndex() -> i32;
            inst fn get_isEditorOnly() -> bool;
            inst fn get_isInactiveInEditor() -> bool;
            inst fn get_isRuntimeOnly() -> bool;
            inst fn get_queryPath() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_onSetDirty(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>>>);
            inst fn set_children(value: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>);
            inst fn set_displayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_flags(value: crate::UnityEngine::Rendering::DebugUI_Flags);
            inst fn set_groupIndex(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+ProgressBarValue")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/ProgressBarValue", feature = "UnityEngine+Rendering+DebugUI+ProgressBarValue")]
    class DebugUI_ProgressBarValue: crate::UnityEngine::Rendering::DebugUI_Value {
        fields {
            pub min: f32,
            pub max: f32,
        }
        methods {
            virtual(13) fn FormatString(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            static fn _FormatString_g__Remap01_2_0(v: f32, x0: f32, y0: f32) -> f32 = "<FormatString>g__Remap01|2_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+RenderingLayerField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/RenderingLayerField", feature = "UnityEngine+Rendering+DebugUI+RenderingLayerField")]
    class DebugUI_RenderingLayerField: crate::UnityEngine::Rendering::DebugUI_Field_1<crate::UnityEngine::RenderingLayerMask> {
        implements {
            crate::UnityEngine::Rendering::DebugUI_IContainer,
        }
        fields {
            pub m_RenderingLayersNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_DefinedRenderingLayersCount: i32,
            pub m_RenderingLayersColors: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>,
            pub _getRenderingLayerColor_k__BackingField: __il::Gc<crate::System::Func_2<i32, crate::UnityEngine::Vector4>>,
            pub _setRenderingLayerColor_k__BackingField: __il::Gc<crate::System::Action_2<crate::UnityEngine::Vector4, i32>>,
        }
        methods {
            virtual(11) fn GenerateQueryPath();
            ctor fn New();
            inst fn Resize();
            inst fn _ctor() = ".ctor";
            inst fn get_children() -> __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>;
            inst fn get_getRenderingLayerColor() -> __il::Gc<crate::System::Func_2<i32, crate::UnityEngine::Vector4>>;
            inst fn get_maxRenderingLayerCount() -> i32;
            inst fn get_renderingLayersNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_setRenderingLayerColor() -> __il::Gc<crate::System::Action_2<crate::UnityEngine::Vector4, i32>>;
            inst fn set_getRenderingLayerColor(value: __il::Gc<crate::System::Func_2<i32, crate::UnityEngine::Vector4>>);
            inst fn set_setRenderingLayerColor(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Vector4, i32>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+RuntimeDebugShadersMessageBox")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/RuntimeDebugShadersMessageBox", feature = "UnityEngine+Rendering+DebugUI+RuntimeDebugShadersMessageBox")]
    class DebugUI_RuntimeDebugShadersMessageBox: crate::UnityEngine::Rendering::DebugUI_MessageBox {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Table")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Table", feature = "UnityEngine+Rendering+DebugUI+Table")]
    class DebugUI_Table: crate::UnityEngine::Rendering::DebugUI_Container {
        fields {
            pub isReadOnly: bool,
            pub m_Header: __il::Gc<__il::Il2CppArray<bool>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Table+Row")]
            pub Row = crate::UnityEngine::Rendering::DebugUI_Table_Row;
        }
        methods {
            inst fn GetColumnVisibility(index: i32) -> bool;
            ctor fn New();
            virtual(16) fn OnItemAdded(sender: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>, e: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventArgs_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>);
            virtual(17) fn OnItemRemoved(sender: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>, e: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventArgs_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>);
            inst fn SetColumnVisibility(index: i32, visible: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_VisibleColumns() -> __il::Gc<__il::Il2CppArray<bool>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Table+Row")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Table/Row", feature = "UnityEngine+Rendering+DebugUI+Table+Row")]
    class DebugUI_Table_Row: crate::UnityEngine::Rendering::DebugUI_Foldout {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+UIntField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/UIntField", feature = "UnityEngine+Rendering+DebugUI+UIntField")]
    class DebugUI_UIntField: crate::UnityEngine::Rendering::DebugUI_Field_1<u32> {
        fields {
            pub min: __il::Gc<crate::System::Func_1<u32>>,
            pub max: __il::Gc<crate::System::Func_1<u32>>,
            pub incStep: u32,
            pub intStepMult: u32,
        }
        methods {
            ctor fn New();
            virtual(15) fn ValidateValue(value: u32) -> u32;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+VBox")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/VBox", feature = "UnityEngine+Rendering+DebugUI+VBox")]
    class DebugUI_VBox: crate::UnityEngine::Rendering::DebugUI_Container {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Value")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Value", feature = "UnityEngine+Rendering+DebugUI+Value")]
    class DebugUI_Value: crate::UnityEngine::Rendering::DebugUI_Widget {
        fields {
            pub _getter_k__BackingField: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppObject>>>,
            pub refreshRate: f32,
            pub formatString: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(13) fn FormatString(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn GetValue() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_getter() -> __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn set_getter(value: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppObject>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+ValueTuple")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/ValueTuple", feature = "UnityEngine+Rendering+DebugUI+ValueTuple")]
    class DebugUI_ValueTuple: crate::UnityEngine::Rendering::DebugUI_Widget {
        fields {
            pub values: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Value>>>,
            pub pinnedElementIndex: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_numElements() -> i32;
            inst fn get_refreshRate() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Vector2Field")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Vector2Field", feature = "UnityEngine+Rendering+DebugUI+Vector2Field")]
    class DebugUI_Vector2Field: crate::UnityEngine::Rendering::DebugUI_Field_1<crate::UnityEngine::Vector2> {
        fields {
            pub incStep: f32,
            pub incStepMult: f32,
            pub decimals: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Vector3Field")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Vector3Field", feature = "UnityEngine+Rendering+DebugUI+Vector3Field")]
    class DebugUI_Vector3Field: crate::UnityEngine::Rendering::DebugUI_Field_1<crate::UnityEngine::Vector3> {
        fields {
            pub incStep: f32,
            pub incStepMult: f32,
            pub decimals: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Vector4Field")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Vector4Field", feature = "UnityEngine+Rendering+DebugUI+Vector4Field")]
    class DebugUI_Vector4Field: crate::UnityEngine::Rendering::DebugUI_Field_1<crate::UnityEngine::Vector4> {
        fields {
            pub incStep: f32,
            pub incStepMult: f32,
            pub decimals: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Widget")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Widget", feature = "UnityEngine+Rendering+DebugUI+Widget")]
    class DebugUI_Widget: __il::Il2CppObject, contract = DebugUI_Widget_Methods {
        fields {
            pub _order_k__BackingField: i32,
            pub m_Panel: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>,
            pub m_Parent: __il::Gc<crate::UnityEngine::Rendering::DebugUI_IContainer>,
            pub _flags_k__BackingField: crate::UnityEngine::Rendering::DebugUI_Flags,
            pub _displayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _tooltip_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _queryPath_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub isHiddenCallback: __il::Gc<crate::System::Func_1<bool>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugUI+Widget+NameAndTooltip")]
            pub NameAndTooltip = crate::UnityEngine::Rendering::DebugUI_Widget_NameAndTooltip;
        }
        methods {
            virtual(11) fn GenerateQueryPath();
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_flags() -> crate::UnityEngine::Rendering::DebugUI_Flags;
            inst fn get_isEditorOnly() -> bool;
            inst fn get_isHidden() -> bool;
            inst fn get_isInactiveInEditor() -> bool;
            inst fn get_isRuntimeOnly() -> bool;
            inst fn get_order() -> i32;
            virtual(4) fn get_panel() -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>;
            virtual(6) fn get_parent() -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_IContainer>;
            inst fn get_queryPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_tooltip() -> __il::Gc<__il::Il2CppString>;
            inst fn set_displayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_flags(value: crate::UnityEngine::Rendering::DebugUI_Flags);
            inst fn set_nameAndTooltip(value: crate::UnityEngine::Rendering::DebugUI_Widget_NameAndTooltip);
            inst fn set_order(value: i32);
            virtual(5) fn set_panel(value: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>);
            virtual(7) fn set_parent(value: __il::Gc<crate::UnityEngine::Rendering::DebugUI_IContainer>);
            inst fn set_queryPath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_tooltip(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUI+Widget+NameAndTooltip")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUI/Widget/NameAndTooltip", feature = "UnityEngine+Rendering+DebugUI+Widget+NameAndTooltip")]
    struct DebugUI_Widget_NameAndTooltip {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub tooltip: __il::Gc<__il::Il2CppString>,
        }
    }
}
