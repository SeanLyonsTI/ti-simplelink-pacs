#[doc = "Register `CTA` reader"]
pub type R = crate::R<CtaSpec>;
#[doc = "Register `CTA` writer"]
pub type W = crate::W<CtaSpec>;
#[doc = "Receive or Send This bit-field specifies the next operation with addressed target CTA.SA.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rs {
    #[doc = "1: Receive data from target"]
    En = 1,
    #[doc = "0: Transmit/send data to target"]
    Dis = 0,
}
impl From<Rs> for bool {
    #[inline(always)]
    fn from(variant: Rs) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RS` reader - Receive or Send This bit-field specifies the next operation with addressed target CTA.SA."]
pub type RsR = crate::BitReader<Rs>;
impl RsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rs {
        match self.bits {
            true => Rs::En,
            false => Rs::Dis,
        }
    }
    #[doc = "Receive data from target"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rs::En
    }
    #[doc = "Transmit/send data to target"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rs::Dis
    }
}
#[doc = "Field `RS` writer - Receive or Send This bit-field specifies the next operation with addressed target CTA.SA."]
pub type RsW<'a, REG> = crate::BitWriter<'a, REG, Rs>;
impl<'a, REG> RsW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Receive data from target"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rs::En)
    }
    #[doc = "Transmit/send data to target"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rs::Dis)
    }
}
#[doc = "Field `SA` reader - Controller target address Defines which target is addressed for the transaction in controller mode"]
pub type SaR = crate::FieldReader;
#[doc = "Field `SA` writer - Controller target address Defines which target is addressed for the transaction in controller mode"]
pub type SaW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
impl R {
    #[doc = "Bit 0 - Receive or Send This bit-field specifies the next operation with addressed target CTA.SA."]
    #[inline(always)]
    pub fn rs(&self) -> RsR {
        RsR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:7 - Controller target address Defines which target is addressed for the transaction in controller mode"]
    #[inline(always)]
    pub fn sa(&self) -> SaR {
        SaR::new(((self.bits >> 1) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Receive or Send This bit-field specifies the next operation with addressed target CTA.SA."]
    #[inline(always)]
    #[must_use]
    pub fn rs(&mut self) -> RsW<CtaSpec> {
        RsW::new(self, 0)
    }
    #[doc = "Bits 1:7 - Controller target address Defines which target is addressed for the transaction in controller mode"]
    #[inline(always)]
    #[must_use]
    pub fn sa(&mut self) -> SaW<CtaSpec> {
        SaW::new(self, 1)
    }
}
#[doc = "Controller target address This register contains seven address bits of the target to be accessed by the controller (a6-a0), and an CTA.RS bit determining if the next operation is a receive or transmit\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cta::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cta::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtaSpec;
impl crate::RegisterSpec for CtaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cta::R`](R) reader structure"]
impl crate::Readable for CtaSpec {}
#[doc = "`write(|w| ..)` method takes [`cta::W`](W) writer structure"]
impl crate::Writable for CtaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CTA to value 0"]
impl crate::Resettable for CtaSpec {
    const RESET_VALUE: u32 = 0;
}
