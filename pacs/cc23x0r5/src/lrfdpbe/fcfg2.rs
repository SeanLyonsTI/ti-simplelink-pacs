#[doc = "Register `FCFG2` reader"]
pub type R = crate::R<Fcfg2Spec>;
#[doc = "Register `FCFG2` writer"]
pub type W = crate::W<Fcfg2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Txsize {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Ones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Txsize> for u8 {
    #[inline(always)]
    fn from(variant: Txsize) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Txsize {
    type Ux = u8;
}
impl crate::IsEnum for Txsize {}
#[doc = "Field `TXSIZE` reader - Internal. Only to be used through TI provided API."]
pub type TxsizeR = crate::FieldReader<Txsize>;
impl TxsizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Txsize> {
        match self.bits {
            255 => Some(Txsize::Ones),
            0 => Some(Txsize::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Txsize::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Txsize::Zeros
    }
}
#[doc = "Field `TXSIZE` writer - Internal. Only to be used through TI provided API."]
pub type TxsizeW<'a, REG> = crate::FieldWriter<'a, REG, 8, Txsize>;
impl<'a, REG> TxsizeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Txsize::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Txsize::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Txhsize {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Word = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Halfw = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Byte = 0,
}
impl From<Txhsize> for u8 {
    #[inline(always)]
    fn from(variant: Txhsize) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Txhsize {
    type Ux = u8;
}
impl crate::IsEnum for Txhsize {}
#[doc = "Field `TXHSIZE` reader - Internal. Only to be used through TI provided API."]
pub type TxhsizeR = crate::FieldReader<Txhsize>;
impl TxhsizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Txhsize> {
        match self.bits {
            2 => Some(Txhsize::Word),
            1 => Some(Txhsize::Halfw),
            0 => Some(Txhsize::Byte),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_word(&self) -> bool {
        *self == Txhsize::Word
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_halfw(&self) -> bool {
        *self == Txhsize::Halfw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_byte(&self) -> bool {
        *self == Txhsize::Byte
    }
}
#[doc = "Field `TXHSIZE` writer - Internal. Only to be used through TI provided API."]
pub type TxhsizeW<'a, REG> = crate::FieldWriter<'a, REG, 3, Txhsize>;
impl<'a, REG> TxhsizeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn word(self) -> &'a mut crate::W<REG> {
        self.variant(Txhsize::Word)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn halfw(self) -> &'a mut crate::W<REG> {
        self.variant(Txhsize::Halfw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn byte(self) -> &'a mut crate::W<REG> {
        self.variant(Txhsize::Byte)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txsize(&self) -> TxsizeR {
        TxsizeR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txhsize(&self) -> TxhsizeR {
        TxhsizeR::new(((self.bits >> 8) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txsize(&mut self) -> TxsizeW<Fcfg2Spec> {
        TxsizeW::new(self, 0)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txhsize(&mut self) -> TxhsizeW<Fcfg2Spec> {
        TxhsizeW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Fcfg2Spec;
impl crate::RegisterSpec for Fcfg2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fcfg2::R`](R) reader structure"]
impl crate::Readable for Fcfg2Spec {}
#[doc = "`write(|w| ..)` method takes [`fcfg2::W`](W) writer structure"]
impl crate::Writable for Fcfg2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FCFG2 to value 0"]
impl crate::Resettable for Fcfg2Spec {
    const RESET_VALUE: u32 = 0;
}
