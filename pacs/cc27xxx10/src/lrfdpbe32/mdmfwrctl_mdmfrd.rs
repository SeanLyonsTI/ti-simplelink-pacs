#[doc = "Register `MDMFWRCTL_MDMFRD` reader"]
pub type R = crate::R<MdmfwrctlMdmfrdSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Payloadout {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Payloadout> for u16 {
    #[inline(always)]
    fn from(variant: Payloadout) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Payloadout {
    type Ux = u16;
}
impl crate::IsEnum for Payloadout {}
#[doc = "Field `PAYLOADOUT` reader - Internal. Only to be used through TI provided API."]
pub type PayloadoutR = crate::FieldReader<Payloadout>;
impl PayloadoutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Payloadout> {
        match self.bits {
            65535 => Some(Payloadout::Allones),
            0 => Some(Payloadout::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Payloadout::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Payloadout::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Wordszwr {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Bits16 = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    Bits15 = 14,
    #[doc = "13: Internal. Only to be used through TI provided API."]
    Bits14 = 13,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    Bits13 = 12,
    #[doc = "11: Internal. Only to be used through TI provided API."]
    Bits12 = 11,
    #[doc = "10: Internal. Only to be used through TI provided API."]
    Bits11 = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    Bits10 = 9,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    Bits9 = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Bits8 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Bits7 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Bits6 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Bits5 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Bits4 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bits3 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Bits2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Bits1 = 0,
}
impl From<Wordszwr> for u8 {
    #[inline(always)]
    fn from(variant: Wordszwr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Wordszwr {
    type Ux = u8;
}
impl crate::IsEnum for Wordszwr {}
#[doc = "Field `WORDSZWR` reader - Internal. Only to be used through TI provided API."]
pub type WordszwrR = crate::FieldReader<Wordszwr>;
impl WordszwrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Wordszwr {
        match self.bits {
            15 => Wordszwr::Bits16,
            14 => Wordszwr::Bits15,
            13 => Wordszwr::Bits14,
            12 => Wordszwr::Bits13,
            11 => Wordszwr::Bits12,
            10 => Wordszwr::Bits11,
            9 => Wordszwr::Bits10,
            8 => Wordszwr::Bits9,
            7 => Wordszwr::Bits8,
            6 => Wordszwr::Bits7,
            5 => Wordszwr::Bits6,
            4 => Wordszwr::Bits5,
            3 => Wordszwr::Bits4,
            2 => Wordszwr::Bits3,
            1 => Wordszwr::Bits2,
            0 => Wordszwr::Bits1,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits16(&self) -> bool {
        *self == Wordszwr::Bits16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits15(&self) -> bool {
        *self == Wordszwr::Bits15
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits14(&self) -> bool {
        *self == Wordszwr::Bits14
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits13(&self) -> bool {
        *self == Wordszwr::Bits13
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits12(&self) -> bool {
        *self == Wordszwr::Bits12
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits11(&self) -> bool {
        *self == Wordszwr::Bits11
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits10(&self) -> bool {
        *self == Wordszwr::Bits10
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits9(&self) -> bool {
        *self == Wordszwr::Bits9
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits8(&self) -> bool {
        *self == Wordszwr::Bits8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits7(&self) -> bool {
        *self == Wordszwr::Bits7
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits6(&self) -> bool {
        *self == Wordszwr::Bits6
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits5(&self) -> bool {
        *self == Wordszwr::Bits5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits4(&self) -> bool {
        *self == Wordszwr::Bits4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits3(&self) -> bool {
        *self == Wordszwr::Bits3
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits2(&self) -> bool {
        *self == Wordszwr::Bits2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits1(&self) -> bool {
        *self == Wordszwr::Bits1
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn payloadout(&self) -> PayloadoutR {
        PayloadoutR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn wordszwr(&self) -> WordszwrR {
        WordszwrR::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfwrctl_mdmfrd::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmfwrctlMdmfrdSpec;
impl crate::RegisterSpec for MdmfwrctlMdmfrdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmfwrctl_mdmfrd::R`](R) reader structure"]
impl crate::Readable for MdmfwrctlMdmfrdSpec {}
#[doc = "`reset()` method sets MDMFWRCTL_MDMFRD to value 0"]
impl crate::Resettable for MdmfwrctlMdmfrdSpec {
    const RESET_VALUE: u32 = 0;
}
