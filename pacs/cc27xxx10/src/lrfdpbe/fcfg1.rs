#[doc = "Register `FCFG1` reader"]
pub type R = crate::R<Fcfg1Spec>;
#[doc = "Register `FCFG1` writer"]
pub type W = crate::W<Fcfg1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Txstrt {
    #[doc = "511: Internal. Only to be used through TI provided API."]
    Ones = 511,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Txstrt> for u16 {
    #[inline(always)]
    fn from(variant: Txstrt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Txstrt {
    type Ux = u16;
}
impl crate::IsEnum for Txstrt {}
#[doc = "Field `TXSTRT` reader - Internal. Only to be used through TI provided API."]
pub type TxstrtR = crate::FieldReader<Txstrt>;
impl TxstrtR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Txstrt> {
        match self.bits {
            511 => Some(Txstrt::Ones),
            0 => Some(Txstrt::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Txstrt::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Txstrt::Zeros
    }
}
#[doc = "Field `TXSTRT` writer - Internal. Only to be used through TI provided API."]
pub type TxstrtW<'a, REG> = crate::FieldWriter<'a, REG, 9, Txstrt>;
impl<'a, REG> TxstrtW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Txstrt::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Txstrt::Zeros)
    }
}
impl R {
    #[doc = "Bits 0:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txstrt(&self) -> TxstrtR {
        TxstrtR::new((self.bits & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txstrt(&mut self) -> TxstrtW<Fcfg1Spec> {
        TxstrtW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Fcfg1Spec;
impl crate::RegisterSpec for Fcfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fcfg1::R`](R) reader structure"]
impl crate::Readable for Fcfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`fcfg1::W`](W) writer structure"]
impl crate::Writable for Fcfg1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FCFG1 to value 0"]
impl crate::Resettable for Fcfg1Spec {
    const RESET_VALUE: u32 = 0;
}
