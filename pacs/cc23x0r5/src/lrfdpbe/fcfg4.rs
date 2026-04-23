#[doc = "Register `FCFG4` reader"]
pub type R = crate::R<Fcfg4Spec>;
#[doc = "Register `FCFG4` writer"]
pub type W = crate::W<Fcfg4Spec>;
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
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxsize(&self) -> RxsizeR {
        RxsizeR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxhsize(&self) -> RxhsizeR {
        RxhsizeR::new(((self.bits >> 8) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxsize(&mut self) -> RxsizeW<Fcfg4Spec> {
        RxsizeW::new(self, 0)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxhsize(&mut self) -> RxhsizeW<Fcfg4Spec> {
        RxhsizeW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg4::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg4::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Fcfg4Spec;
impl crate::RegisterSpec for Fcfg4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fcfg4::R`](R) reader structure"]
impl crate::Readable for Fcfg4Spec {}
#[doc = "`write(|w| ..)` method takes [`fcfg4::W`](W) writer structure"]
impl crate::Writable for Fcfg4Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FCFG4 to value 0"]
impl crate::Resettable for Fcfg4Spec {
    const RESET_VALUE: u32 = 0;
}
