#[doc = "Register `STMPCTL` reader"]
pub type R = crate::R<StmpctlSpec>;
#[doc = "Register `STMPCTL` writer"]
pub type W = crate::W<StmpctlSpec>;
#[doc = "This field configures the samplestamp generator. The samplestamp generator must only be enabled after it has been properly configured. When cleared, all samplestamp generator counters and capture values are cleared.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stmpen {
    #[doc = "1: Enable the samplestamp generator"]
    En = 1,
    #[doc = "0: Disable the samplestamp generator"]
    Dis = 0,
}
impl From<Stmpen> for bool {
    #[inline(always)]
    fn from(variant: Stmpen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STMPEN` reader - This field configures the samplestamp generator. The samplestamp generator must only be enabled after it has been properly configured. When cleared, all samplestamp generator counters and capture values are cleared."]
pub type StmpenR = crate::BitReader<Stmpen>;
impl StmpenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Stmpen {
        match self.bits {
            true => Stmpen::En,
            false => Stmpen::Dis,
        }
    }
    #[doc = "Enable the samplestamp generator"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Stmpen::En
    }
    #[doc = "Disable the samplestamp generator"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Stmpen::Dis
    }
}
#[doc = "Field `STMPEN` writer - This field configures the samplestamp generator. The samplestamp generator must only be enabled after it has been properly configured. When cleared, all samplestamp generator counters and capture values are cleared."]
pub type StmpenW<'a, REG> = crate::BitWriter<'a, REG, Stmpen>;
impl<'a, REG> StmpenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable the samplestamp generator"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Stmpen::En)
    }
    #[doc = "Disable the samplestamp generator"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Stmpen::Dis)
    }
}
#[doc = "Field `INRDY` reader - This field is low until the input pins are ready to be started by the samplestamp generator. When started (that is STMPINTRIG equals the WCLK counter) the bit goes back low."]
pub type InrdyR = crate::BitReader;
#[doc = "Field `OUTRDY` reader - This field is low until the output pins are ready to be started by the samplestamp generator. When started (that is STMPOUTTRIG equals the WCLK counter) the bit goes back low."]
pub type OutrdyR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - This field configures the samplestamp generator. The samplestamp generator must only be enabled after it has been properly configured. When cleared, all samplestamp generator counters and capture values are cleared."]
    #[inline(always)]
    pub fn stmpen(&self) -> StmpenR {
        StmpenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - This field is low until the input pins are ready to be started by the samplestamp generator. When started (that is STMPINTRIG equals the WCLK counter) the bit goes back low."]
    #[inline(always)]
    pub fn inrdy(&self) -> InrdyR {
        InrdyR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This field is low until the output pins are ready to be started by the samplestamp generator. When started (that is STMPOUTTRIG equals the WCLK counter) the bit goes back low."]
    #[inline(always)]
    pub fn outrdy(&self) -> OutrdyR {
        OutrdyR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - This field configures the samplestamp generator. The samplestamp generator must only be enabled after it has been properly configured. When cleared, all samplestamp generator counters and capture values are cleared."]
    #[inline(always)]
    #[must_use]
    pub fn stmpen(&mut self) -> StmpenW<StmpctlSpec> {
        StmpenW::new(self, 0)
    }
}
#[doc = "This register controls the samplestamp generator.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`stmpctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StmpctlSpec;
impl crate::RegisterSpec for StmpctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stmpctl::R`](R) reader structure"]
impl crate::Readable for StmpctlSpec {}
#[doc = "`write(|w| ..)` method takes [`stmpctl::W`](W) writer structure"]
impl crate::Writable for StmpctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets STMPCTL to value 0"]
impl crate::Resettable for StmpctlSpec {
    const RESET_VALUE: u32 = 0;
}
