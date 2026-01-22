pub struct InputValidator {}

impl InputValidator {
    pub fn validate_service_type(service_type: u8) -> Result<(), String> {
        match service_type {
            0 | 1 => Ok(()),
            _ => panic!("入力値が不正です。0または1を入力してください。"),
        }
    }

    pub fn validate_register_type(register_type: u8) -> Result<(), String> {
        match register_type {
            0 | 1 => Ok(()),
            _ => panic!("登録種別の入力値が不正です。0または1を入力してください。"),
        }
    }

    pub fn validate_category_type(register_type: u8, category_type: u8) {
        if register_type == 0 {
            match category_type {
                0 | 1 | 2 => {}
                _ => panic!("カテゴリの入力が不正です。0、1、または2を入力してください。"),
            }
        } else {
            match category_type {
                0 | 1 | 2 => {}
                _ => panic!("カテゴリの入力が不正です。0、1、または2を入力してください。"),
            }
        }
    }
}
