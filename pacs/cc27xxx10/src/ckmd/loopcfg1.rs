#[doc = "Register `LOOPCFG1` reader"]
pub type R = crate::R<Loopcfg1Spec>;
#[doc = "Register `LOOPCFG1` writer"]
pub type W = crate::W<Loopcfg1Spec>;
#[doc = "Field `KIOFF` reader - Based on HFTRACKCTRL.UNDERCLK configuration, after an event is triggerred, KI of the HFOSC tracking loop will be reduced by this amount."]
pub type KioffR = crate::FieldReader;
#[doc = "Field `KIOFF` writer - Based on HFTRACKCTRL.UNDERCLK configuration, after an event is triggerred, KI of the HFOSC tracking loop will be reduced by this amount."]
pub type KioffW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `UNDERCLKCNT` reader - Timer to trigger HFOSC underclocking. The timer will run at approximately 32.768 KHz."]
pub type UnderclkcntR = crate::FieldReader<u32>;
#[doc = "Field `UNDERCLKCNT` writer - Timer to trigger HFOSC underclocking. The timer will run at approximately 32.768 KHz."]
pub type UnderclkcntW<'a, REG> = crate::FieldWriter<'a, REG, 19, u32>;
#[doc = "Configuration to enable the interrupt when the HFOSC tracking loop has settled. The interrupt will be based on LOOPCFG.SETTLED_TARGET.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settleirq {
    #[doc = "1: Enable the interrupt to indicate that HFOSC tracking loop has settled."]
    Enable = 1,
    #[doc = "0: Disable the interrupt to indicate that HFOSC tracking loop has settled."]
    Disable = 0,
}
impl From<Settleirq> for bool {
    #[inline(always)]
    fn from(variant: Settleirq) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SETTLEIRQ` reader - Configuration to enable the interrupt when the HFOSC tracking loop has settled. The interrupt will be based on LOOPCFG.SETTLED_TARGET."]
pub type SettleirqR = crate::BitReader<Settleirq>;
impl SettleirqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Settleirq {
        match self.bits {
            true => Settleirq::Enable,
            false => Settleirq::Disable,
        }
    }
    #[doc = "Enable the interrupt to indicate that HFOSC tracking loop has settled."]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == Settleirq::Enable
    }
    #[doc = "Disable the interrupt to indicate that HFOSC tracking loop has settled."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Settleirq::Disable
    }
}
#[doc = "Field `SETTLEIRQ` writer - Configuration to enable the interrupt when the HFOSC tracking loop has settled. The interrupt will be based on LOOPCFG.SETTLED_TARGET."]
pub type SettleirqW<'a, REG> = crate::BitWriter<'a, REG, Settleirq>;
impl<'a, REG> SettleirqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable the interrupt to indicate that HFOSC tracking loop has settled."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(Settleirq::Enable)
    }
    #[doc = "Disable the interrupt to indicate that HFOSC tracking loop has settled."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Settleirq::Disable)
    }
}
impl R {
    #[doc = "Bits 0:5 - Based on HFTRACKCTRL.UNDERCLK configuration, after an event is triggerred, KI of the HFOSC tracking loop will be reduced by this amount."]
    #[inline(always)]
    pub fn kioff(&self) -> KioffR {
        KioffR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:24 - Timer to trigger HFOSC underclocking. The timer will run at approximately 32.768 KHz."]
    #[inline(always)]
    pub fn underclkcnt(&self) -> UnderclkcntR {
        UnderclkcntR::new((self.bits >> 6) & 0x0007_ffff)
    }
    #[doc = "Bit 25 - Configuration to enable the interrupt when the HFOSC tracking loop has settled. The interrupt will be based on LOOPCFG.SETTLED_TARGET."]
    #[inline(always)]
    pub fn settleirq(&self) -> SettleirqR {
        SettleirqR::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:5 - Based on HFTRACKCTRL.UNDERCLK configuration, after an event is triggerred, KI of the HFOSC tracking loop will be reduced by this amount."]
    #[inline(always)]
    #[must_use]
    pub fn kioff(&mut self) -> KioffW<Loopcfg1Spec> {
        KioffW::new(self, 0)
    }
    #[doc = "Bits 6:24 - Timer to trigger HFOSC underclocking. The timer will run at approximately 32.768 KHz."]
    #[inline(always)]
    #[must_use]
    pub fn underclkcnt(&mut self) -> UnderclkcntW<Loopcfg1Spec> {
        UnderclkcntW::new(self, 6)
    }
    #[doc = "Bit 25 - Configuration to enable the interrupt when the HFOSC tracking loop has settled. The interrupt will be based on LOOPCFG.SETTLED_TARGET."]
    #[inline(always)]
    #[must_use]
    pub fn settleirq(&mut self) -> SettleirqW<Loopcfg1Spec> {
        SettleirqW::new(self, 25)
    }
}
#[doc = "Configuration Register for underclocking HFOSC\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`loopcfg1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`loopcfg1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Loopcfg1Spec;
impl crate::RegisterSpec for Loopcfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`loopcfg1::R`](R) reader structure"]
impl crate::Readable for Loopcfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`loopcfg1::W`](W) writer structure"]
impl crate::Writable for Loopcfg1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LOOPCFG1 to value 0x3f"]
impl crate::Resettable for Loopcfg1Spec {
    const RESET_VALUE: u32 = 0x3f;
}
