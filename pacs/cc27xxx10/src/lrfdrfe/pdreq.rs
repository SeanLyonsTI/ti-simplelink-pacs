#[doc = "Register `PDREQ` reader"]
pub type R = crate::R<PdreqSpec>;
#[doc = "Register `PDREQ` writer"]
pub type W = crate::W<PdreqSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topsmpdreq {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Topsmpdreq> for bool {
    #[inline(always)]
    fn from(variant: Topsmpdreq) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TOPSMPDREQ` reader - Internal. Only to be used through TI provided API."]
pub type TopsmpdreqR = crate::BitReader<Topsmpdreq>;
impl TopsmpdreqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Topsmpdreq {
        match self.bits {
            true => Topsmpdreq::One,
            false => Topsmpdreq::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Topsmpdreq::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Topsmpdreq::Zero
    }
}
#[doc = "Field `TOPSMPDREQ` writer - Internal. Only to be used through TI provided API."]
pub type TopsmpdreqW<'a, REG> = crate::BitWriter<'a, REG, Topsmpdreq>;
impl<'a, REG> TopsmpdreqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Topsmpdreq::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Topsmpdreq::Zero)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn topsmpdreq(&self) -> TopsmpdreqR {
        TopsmpdreqR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn topsmpdreq(&mut self) -> TopsmpdreqW<PdreqSpec> {
        TopsmpdreqW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pdreq::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pdreq::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PdreqSpec;
impl crate::RegisterSpec for PdreqSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pdreq::R`](R) reader structure"]
impl crate::Readable for PdreqSpec {}
#[doc = "`write(|w| ..)` method takes [`pdreq::W`](W) writer structure"]
impl crate::Writable for PdreqSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PDREQ to value 0"]
impl crate::Resettable for PdreqSpec {
    const RESET_VALUE: u32 = 0;
}
