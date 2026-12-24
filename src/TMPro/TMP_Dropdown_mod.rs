use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_Dropdown")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Dropdown", feature = "TMPro+TMP_Dropdown")]
    class TMP_Dropdown: crate::UnityEngine::UI::Selectable, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::ICancelHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerClickHandler,
            crate::UnityEngine::EventSystems::ISubmitHandler,
        }
        fields {
            pub m_Template: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_CaptionText: __il::Gc<crate::TMPro::TMP_Text>,
            pub m_CaptionImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub m_Placeholder: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub m_ItemText: __il::Gc<crate::TMPro::TMP_Text>,
            pub m_ItemImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub m_Value: i32,
            pub m_MultiSelect: bool,
            pub m_Options: __il::Gc<crate::TMPro::TMP_Dropdown_OptionDataList>,
            pub m_OnValueChanged: __il::Gc<crate::TMPro::TMP_Dropdown_DropdownEvent>,
            pub m_AlphaFadeSpeed: f32,
            pub m_Dropdown: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_Blocker: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_Items: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Dropdown_DropdownItem>>>,
            pub m_AlphaTweenRunner: __il::Gc<crate::TMPro::TweenRunner_1<crate::TMPro::FloatTween>>,
            pub validTemplate: bool,
            pub m_Coroutine: __il::Gc<crate::UnityEngine::Coroutine>,
        }
        types {
            #[cfg(feature = "TMPro+TMP_Dropdown+DropdownEvent")]
            pub DropdownEvent = crate::TMPro::TMP_Dropdown_DropdownEvent;
            #[cfg(feature = "TMPro+TMP_Dropdown+DropdownItem")]
            pub DropdownItem = crate::TMPro::TMP_Dropdown_DropdownItem;
            #[cfg(feature = "TMPro+TMP_Dropdown+OptionData")]
            pub OptionData = crate::TMPro::TMP_Dropdown_OptionData;
            #[cfg(feature = "TMPro+TMP_Dropdown+OptionDataList")]
            pub OptionDataList = crate::TMPro::TMP_Dropdown_OptionDataList;
        }
        methods {
            inst fn AddItem(data: __il::Gc<crate::TMPro::TMP_Dropdown_OptionData>, selected: bool, itemTemplate: __il::Gc<crate::TMPro::TMP_Dropdown_DropdownItem>, items: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Dropdown_DropdownItem>>>) -> __il::Gc<crate::TMPro::TMP_Dropdown_DropdownItem>;
            inst fn AddOptions_List_1_0(options: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Dropdown_OptionData>>>) = "AddOptions";
            inst fn AddOptions_List_1_1(options: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) = "AddOptions";
            inst fn AddOptions_List_1_2(options: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Sprite>>>) = "AddOptions";
            inst fn AlphaFadeList_f32_1(duration: f32, start: f32, end: f32) = "AlphaFadeList";
            inst fn AlphaFadeList_f32_f32_0(duration: f32, alpha: f32) = "AlphaFadeList";
            virtual(4) fn Awake();
            inst fn ClearOptions();
            virtual(45) fn CreateBlocker(rootCanvas: __il::Gc<crate::UnityEngine::Canvas>) -> __il::Gc<crate::UnityEngine::GameObject>;
            virtual(47) fn CreateDropdownList(_cordl_template: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::UnityEngine::GameObject>;
            virtual(49) fn CreateItem(itemTemplate: __il::Gc<crate::TMPro::TMP_Dropdown_DropdownItem>) -> __il::Gc<crate::TMPro::TMP_Dropdown_DropdownItem>;
            inst fn DelayedDestroyDropdownList(delay: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(46) fn DestroyBlocker(blocker: __il::Gc<crate::UnityEngine::GameObject>);
            virtual(48) fn DestroyDropdownList(dropdownList: __il::Gc<crate::UnityEngine::GameObject>);
            virtual(50) fn DestroyItem(item: __il::Gc<crate::TMPro::TMP_Dropdown_DropdownItem>);
            static fn EverythingValue(count: i32) -> i32;
            static fn FirstActiveFlagIndex(value: i32) -> i32;
            static fn GetOrAddComponent<T>(go: __il::Gc<crate::UnityEngine::GameObject>) -> T;
            inst fn Hide();
            inst fn ImmediateDestroyDropdownList();
            static fn IsEverythingValue(count: i32, value: i32) -> bool;
            ctor fn New();
            virtual(44) fn OnCancel(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(7) fn OnDisable();
            virtual(42) fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnSelectItem(toggle: __il::Gc<crate::UnityEngine::UI::Toggle>);
            virtual(43) fn OnSubmit(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn RefreshShownValue();
            inst fn SetAlpha(alpha: f32);
            inst fn SetValue(value: i32, sendCallback: bool);
            inst fn SetValueWithoutNotify(input: i32);
            inst fn SetupTemplate();
            inst fn Show();
            virtual(6) fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_IsExpanded() -> bool;
            inst fn get_MultiSelect() -> bool;
            inst fn get_alphaFadeSpeed() -> f32;
            inst fn get_captionImage() -> __il::Gc<crate::UnityEngine::UI::Image>;
            inst fn get_captionText() -> __il::Gc<crate::TMPro::TMP_Text>;
            inst fn get_itemImage() -> __il::Gc<crate::UnityEngine::UI::Image>;
            inst fn get_itemText() -> __il::Gc<crate::TMPro::TMP_Text>;
            inst fn get_onValueChanged() -> __il::Gc<crate::TMPro::TMP_Dropdown_DropdownEvent>;
            inst fn get_options() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Dropdown_OptionData>>>;
            inst fn get_placeholder() -> __il::Gc<crate::UnityEngine::UI::Graphic>;
            inst fn get_template() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_value() -> i32;
            inst fn set_MultiSelect(value: bool);
            inst fn set_alphaFadeSpeed(value: f32);
            inst fn set_captionImage(value: __il::Gc<crate::UnityEngine::UI::Image>);
            inst fn set_captionText(value: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn set_itemImage(value: __il::Gc<crate::UnityEngine::UI::Image>);
            inst fn set_itemText(value: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn set_onValueChanged(value: __il::Gc<crate::TMPro::TMP_Dropdown_DropdownEvent>);
            inst fn set_options(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Dropdown_OptionData>>>);
            inst fn set_placeholder(value: __il::Gc<crate::UnityEngine::UI::Graphic>);
            inst fn set_template(value: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn set_value(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_Dropdown+DropdownEvent")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Dropdown/DropdownEvent", feature = "TMPro+TMP_Dropdown+DropdownEvent")]
    class TMP_Dropdown_DropdownEvent: crate::UnityEngine::Events::UnityEvent_1<i32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_Dropdown+DropdownItem")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Dropdown/DropdownItem", feature = "TMPro+TMP_Dropdown+DropdownItem")]
    class TMP_Dropdown_DropdownItem: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::ICancelHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
        }
        fields {
            pub m_Text: __il::Gc<crate::TMPro::TMP_Text>,
            pub m_Image: __il::Gc<crate::UnityEngine::UI::Image>,
            pub m_RectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_Toggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
        }
        methods {
            ctor fn New();
            virtual(7) fn OnCancel(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(6) fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn _ctor() = ".ctor";
            inst fn get_image() -> __il::Gc<crate::UnityEngine::UI::Image>;
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_text() -> __il::Gc<crate::TMPro::TMP_Text>;
            inst fn get_toggle() -> __il::Gc<crate::UnityEngine::UI::Toggle>;
            inst fn set_image(value: __il::Gc<crate::UnityEngine::UI::Image>);
            inst fn set_rectTransform(value: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn set_text(value: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn set_toggle(value: __il::Gc<crate::UnityEngine::UI::Toggle>);
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_Dropdown+OptionData")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Dropdown/OptionData", feature = "TMPro+TMP_Dropdown+OptionData")]
    class TMP_Dropdown_OptionData: __il::Il2CppObject {
        fields {
            pub m_Text: __il::Gc<__il::Il2CppString>,
            pub m_Image: __il::Gc<crate::UnityEngine::Sprite>,
            pub m_Color: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(text: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Sprite_Color3(text: __il::Gc<__il::Il2CppString>, image: __il::Gc<crate::UnityEngine::Sprite>, color: crate::UnityEngine::Color);
            ctor fn New_Sprite2(image: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(text: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Sprite_Color3(text: __il::Gc<__il::Il2CppString>, image: __il::Gc<crate::UnityEngine::Sprite>, color: crate::UnityEngine::Color) = ".ctor";
            inst fn _ctor_Sprite2(image: __il::Gc<crate::UnityEngine::Sprite>) = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_image() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_color(value: crate::UnityEngine::Color);
            inst fn set_image(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_Dropdown+OptionDataList")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Dropdown/OptionDataList", feature = "TMPro+TMP_Dropdown+OptionDataList")]
    class TMP_Dropdown_OptionDataList: __il::Il2CppObject {
        fields {
            pub m_Options: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Dropdown_OptionData>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_options() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Dropdown_OptionData>>>;
            inst fn set_options(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Dropdown_OptionData>>>);
        }
    }
}
