//! Odaktaki öğe yazılabilir bir metin alanı mı? (UI Automation)

#![allow(non_upper_case_globals)] // Windows sabit adları

use windows::core::Interface;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
use windows::Win32::UI::Accessibility::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    /// Metin yazılabilir.
    Editable,
    Password,
    /// Yazılabilir bir alan değil (masaüstü, düğme, salt okunur metin…).
    None,
}

/// Çağıran iş parçacığında COM'u başlatır; bir kez çağrılması yeterlidir.
pub fn init_com() {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
}

pub struct Inspector {
    automation: Option<IUIAutomation>,
    remembered: Option<IUIAutomationElement>,
}

impl Inspector {
    pub fn new() -> Self {
        init_com();
        Inspector { automation: unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }.ok(), remembered: None }
    }

    /// Odaktaki öğeyi, sonradan değişip değişmediğini anlamak için saklar.
    pub fn remember_focus(&mut self) {
        self.remembered = self.automation.as_ref().and_then(|a| unsafe { a.GetFocusedElement() }.ok());
    }

    /// Belirlenemezse aynı alan sayılır.
    pub fn focus_unchanged(&self) -> bool {
        let (Some(a), Some(old)) = (&self.automation, &self.remembered) else { return true };
        unsafe { a.GetFocusedElement().and_then(|now| a.CompareElements(&now, old)) }.is_ok_and(|same| same.as_bool())
    }

    /// `has_caret`: klasik Win32 imleci görünüyor; UI Automation sessiz kalırsa yeterli kanıttır.
    pub fn focused(&self, has_caret: bool) -> Field {
        self.query().unwrap_or(if has_caret { Field::Editable } else { Field::None }).max_with(has_caret)
    }

    fn query(&self) -> Option<Field> {
        unsafe {
            let el = self.automation.as_ref()?.GetFocusedElement().ok()?;
            if el.CurrentIsPassword().is_ok_and(|b| b.as_bool()) {
                return Some(Field::Password);
            }
            if let Ok(value) = el.GetCurrentPattern(UIA_ValuePatternId).and_then(|p| p.cast::<IUIAutomationValuePattern>()) {
                return Some(if value.CurrentIsReadOnly().is_ok_and(|r| r.as_bool()) { Field::None } else { Field::Editable });
            }
            let kind = el.CurrentControlType().ok()?;
            // contenteditable alanlar ValuePattern sunmayabilir.
            let editable = kind == UIA_EditControlTypeId
                || (el.CurrentIsKeyboardFocusable().is_ok_and(|b| b.as_bool())
                    && matches!(kind, UIA_DocumentControlTypeId | UIA_GroupControlTypeId | UIA_ComboBoxControlTypeId)
                    && el.GetCurrentPattern(UIA_TextEditPatternId).is_ok());
            Some(if editable { Field::Editable } else { Field::None })
        }
    }
}

impl Field {
    fn max_with(self, has_caret: bool) -> Field {
        if self == Field::None && has_caret { Field::Editable } else { self }
    }
}
