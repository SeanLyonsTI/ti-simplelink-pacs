#[doc = "Register `FCFG4_FCFG3` reader"]
pub type R = crate::R<Fcfg4Fcfg3Spec>;
#[doc = "Register `FCFG4_FCFG3` writer"]
pub type W = crate::W<Fcfg4Fcfg3Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Rxstrt {
    #[doc = "511: Internal. Only to be used through TI provided API."]
    Ones = 511,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Rxstrt> for u16 {
    #[inline(always)]
    fn from(variant: Rxstrt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rxstrt {
    type Ux = u16;
}
impl crate::IsEnum for Rxstrt {}
#[doc = "Field `RXSTRT` reader - Internal. Only to be used through TI provided API."]
pub type RxstrtR = crate::FieldReader<Rxstrt>;
impl RxstrtR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rxstrt> {
        match self.bits {
            511 => Some(Rxstrt::Ones),
            0 => Some(Rxstrt::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Rxstrt::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Rxstrt::Zeros
    }
}
#[doc = "Field `RXSTRT` writer - Internal. Only to be used through TI provided API."]
pub type RxstrtW<'a, REG> = crate::FieldWriter<'a, REG, 9, Rxstrt>;
impl<'a, REG> RxstrtW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Rxstrt::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Rxstrt::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Rxsize {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Ones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Rxsize> for u8 {
    #[inline(always)]
    fn from(variant: Rxsize) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rxsize {
    type Ux = u8;
}
impl crate::IsEnum for Rxsize {}
#[doc = "Field `RXSIZE` reader - Internal. Only to be used through TI provided API."]
pub type RxsizeR = crate::FieldReader<Rxsize>;
impl RxsizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rxsize> {
        match self.bits {
            255 => Some(Rxsize::Ones),
            0 => Some(Rxsize::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Rxsize::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Rxsize::Zeros
    }
}
#[doc = "Field `RXSIZE` writer - Internal. Only to be used through TI provided API."]
pub type RxsizeW<'a, REG> = crate::FieldWriter<'a, REG, 8, Rxsize>;
impl<'a, REG> RxsizeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Rxsize::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Rxsize::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Rxhsize {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Word = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Halfw = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Byte = 0,
}
impl From<Rxhsize> for u8 {
    #[inline(always)]
    fn from(variant: Rxhsize) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rxhsize {
    type Ux = u8;
}
impl crate::IsEnum for Rxhsize {}
#[doc = "Field `RXHSIZE` reader - Internal. Only to be used through TI provided API."]
pub type RxhsizeR = crate::FieldReader<Rxhsize>;
impl RxhsizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rxhsize> {
        match self.bits {
            2 => Some(Rxhsize::Word),
            1 => Some(Rxhsize::Halfw),
            0 => Some(Rxhsize::Byte),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_word(&self) -> bool {
        *self == Rxhsize::Word
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_halfw(&self) -> bool {
        *self == Rxhsize::Halfw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_byte(&self) -> bool {
        *self == Rxhsize::Byte
    }
}
#[doc = "Field `RXHSIZE` writer - Internal. Only to be used through TI provided API."]
pub type RxhsizeW<'a, REG> = crate::FieldWriter<'a, REG, 3, Rxhsize>;
impl<'a, REG> RxhsizeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn word(self) -> &'a mut crate::W<REG> {
        self.variant(Rxhsize::Word)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn halfw(self) -> &'a mut crate::W<REG> {
        self.variant(Rxhsize::Halfw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn byte(self) -> &'a mut crate::W<REG> {
        self.variant(Rxhsize::Byte)
    }
}
impl R {
    #[doc = "Bits 0:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxstrt(&self) -> RxstrtR {
        RxstrtR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxsize(&self) -> RxsizeR {
        RxsizeR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxhsize(&self) -> RxhsizeR {
        RxhsizeR::new(((self.bits >> 24) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxstrt(&mut self) -> RxstrtW<Fcfg4Fcfg3Spec> {
        RxstrtW::new(self, 0)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxsize(&mut self) -> RxsizeW<Fcfg4Fcfg3Spec> {
        RxsizeW::new(self, 16)
    }
    #[doc = "Bits 24:26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxhsize(&mut self) -> RxhsizeW<Fcfg4Fcfg3Spec> {
        RxhsizeW::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg4_fcfg3::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg4_fcfg3::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Fcfg4Fcfg3Spec;
impl crate::RegisterSpec for Fcfg4Fcfg3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fcfg4_fcfg3::R`](R) reader structure"]
impl crate::Readable for Fcfg4Fcfg3Spec {}
#[doc = "`write(|w| ..)` method takes [`fcfg4_fcfg3::W`](W) writer structure"]
impl crate::Writable for Fcfg4Fcfg3Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FCFG4_FCFG3 to value 0"]
impl crate::Resettable for Fcfg4Fcfg3Spec {
    const RESET_VALUE: u32 = 0;
}
