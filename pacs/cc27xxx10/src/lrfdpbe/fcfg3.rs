#[doc = "Register `FCFG3` reader"]
pub type R = crate::R<Fcfg3Spec>;
#[doc = "Register `FCFG3` writer"]
pub type W = crate::W<Fcfg3Spec>;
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
impl R {
    #[doc = "Bits 0:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxstrt(&self) -> RxstrtR {
        RxstrtR::new((self.bits & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxstrt(&mut self) -> RxstrtW<Fcfg3Spec> {
        RxstrtW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg3::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg3::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Fcfg3Spec;
impl crate::RegisterSpec for Fcfg3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fcfg3::R`](R) reader structure"]
impl crate::Readable for Fcfg3Spec {}
#[doc = "`write(|w| ..)` method takes [`fcfg3::W`](W) writer structure"]
impl crate::Writable for Fcfg3Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FCFG3 to value 0"]
impl crate::Resettable for Fcfg3Spec {
    const RESET_VALUE: u32 = 0;
}
