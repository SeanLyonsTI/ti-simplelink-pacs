#[doc = "Register `MSGBOX_CMDPAR2` reader"]
pub type R = crate::R<MsgboxCmdpar2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Cmdpar2Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cmdpar2Val> for u16 {
    #[inline(always)]
    fn from(variant: Cmdpar2Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cmdpar2Val {
    type Ux = u16;
}
impl crate::IsEnum for Cmdpar2Val {}
#[doc = "Field `CMDPAR2_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Cmdpar2ValR = crate::FieldReader<Cmdpar2Val>;
impl Cmdpar2ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cmdpar2Val> {
        match self.bits {
            65535 => Some(Cmdpar2Val::Allones),
            0 => Some(Cmdpar2Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cmdpar2Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cmdpar2Val::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MsgboxVal {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<MsgboxVal> for u8 {
    #[inline(always)]
    fn from(variant: MsgboxVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MsgboxVal {
    type Ux = u8;
}
impl crate::IsEnum for MsgboxVal {}
#[doc = "Field `MSGBOX_VAL` reader - Internal. Only to be used through TI provided API."]
pub type MsgboxValR = crate::FieldReader<MsgboxVal>;
impl MsgboxValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<MsgboxVal> {
        match self.bits {
            255 => Some(MsgboxVal::Allones),
            0 => Some(MsgboxVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == MsgboxVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == MsgboxVal::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmdpar2_val(&self) -> Cmdpar2ValR {
        Cmdpar2ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn msgbox_val(&self) -> MsgboxValR {
        MsgboxValR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`msgbox_cmdpar2::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MsgboxCmdpar2Spec;
impl crate::RegisterSpec for MsgboxCmdpar2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`msgbox_cmdpar2::R`](R) reader structure"]
impl crate::Readable for MsgboxCmdpar2Spec {}
#[doc = "`reset()` method sets MSGBOX_CMDPAR2 to value 0"]
impl crate::Resettable for MsgboxCmdpar2Spec {
    const RESET_VALUE: u32 = 0;
}
