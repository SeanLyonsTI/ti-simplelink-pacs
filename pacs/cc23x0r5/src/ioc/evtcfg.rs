#[doc = "Register `EVTCFG` reader"]
pub type R = crate::R<EvtcfgSpec>;
#[doc = "Register `EVTCFG` writer"]
pub type W = crate::W<EvtcfgSpec>;
#[doc = "Field `DIOSEL` reader - This is used to select DIO for event generation. For example, DIOSEL = 0x0 selects DIO0 and DIOSEL = 0x8 selects DIO8."]
pub type DioselR = crate::FieldReader;
#[doc = "Field `DIOSEL` writer - This is used to select DIO for event generation. For example, DIOSEL = 0x0 selects DIO0 and DIOSEL = 0x8 selects DIO8."]
pub type DioselW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Enables IOC to publish event on AON event fabric when EVTIFG is set.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evten {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Evten> for bool {
    #[inline(always)]
    fn from(variant: Evten) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVTEN` reader - Enables IOC to publish event on AON event fabric when EVTIFG is set."]
pub type EvtenR = crate::BitReader<Evten>;
impl EvtenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Evten {
        match self.bits {
            true => Evten::En,
            false => Evten::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Evten::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Evten::Dis
    }
}
#[doc = "Field `EVTEN` writer - Enables IOC to publish event on AON event fabric when EVTIFG is set."]
pub type EvtenW<'a, REG> = crate::BitWriter<'a, REG, Evten>;
impl<'a, REG> EvtenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Evten::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Evten::Dis)
    }
}
#[doc = "Event flag. It is set when edge is detected on selected DIO. Note: The edge detector flop is cleared for the selected DIO when EVTIFG is cleared by software.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evtifg {
    #[doc = "1: Set ULL event"]
    Set = 1,
    #[doc = "0: Clear ULL event"]
    Clr = 0,
}
impl From<Evtifg> for bool {
    #[inline(always)]
    fn from(variant: Evtifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVTIFG` reader - Event flag. It is set when edge is detected on selected DIO. Note: The edge detector flop is cleared for the selected DIO when EVTIFG is cleared by software."]
pub type EvtifgR = crate::BitReader<Evtifg>;
impl EvtifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Evtifg {
        match self.bits {
            true => Evtifg::Set,
            false => Evtifg::Clr,
        }
    }
    #[doc = "Set ULL event"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Evtifg::Set
    }
    #[doc = "Clear ULL event"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Evtifg::Clr
    }
}
#[doc = "Field `EVTIFG` writer - Event flag. It is set when edge is detected on selected DIO. Note: The edge detector flop is cleared for the selected DIO when EVTIFG is cleared by software."]
pub type EvtifgW<'a, REG> = crate::BitWriter<'a, REG, Evtifg>;
impl<'a, REG> EvtifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set ULL event"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Evtifg::Set)
    }
    #[doc = "Clear ULL event"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Evtifg::Clr)
    }
}
impl R {
    #[doc = "Bits 0:5 - This is used to select DIO for event generation. For example, DIOSEL = 0x0 selects DIO0 and DIOSEL = 0x8 selects DIO8."]
    #[inline(always)]
    pub fn diosel(&self) -> DioselR {
        DioselR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 7 - Enables IOC to publish event on AON event fabric when EVTIFG is set."]
    #[inline(always)]
    pub fn evten(&self) -> EvtenR {
        EvtenR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Event flag. It is set when edge is detected on selected DIO. Note: The edge detector flop is cleared for the selected DIO when EVTIFG is cleared by software."]
    #[inline(always)]
    pub fn evtifg(&self) -> EvtifgR {
        EvtifgR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:5 - This is used to select DIO for event generation. For example, DIOSEL = 0x0 selects DIO0 and DIOSEL = 0x8 selects DIO8."]
    #[inline(always)]
    #[must_use]
    pub fn diosel(&mut self) -> DioselW<EvtcfgSpec> {
        DioselW::new(self, 0)
    }
    #[doc = "Bit 7 - Enables IOC to publish event on AON event fabric when EVTIFG is set."]
    #[inline(always)]
    #[must_use]
    pub fn evten(&mut self) -> EvtenW<EvtcfgSpec> {
        EvtenW::new(self, 7)
    }
    #[doc = "Bit 8 - Event flag. It is set when edge is detected on selected DIO. Note: The edge detector flop is cleared for the selected DIO when EVTIFG is cleared by software."]
    #[inline(always)]
    #[must_use]
    pub fn evtifg(&mut self) -> EvtifgW<EvtcfgSpec> {
        EvtifgW::new(self, 8)
    }
}
#[doc = "Event configuration. This register is used to select DIO for IOC to publish event on ULL event fabric. It also contains enable bit that is used to mask the event and event flag bit.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EvtcfgSpec;
impl crate::RegisterSpec for EvtcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evtcfg::R`](R) reader structure"]
impl crate::Readable for EvtcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`evtcfg::W`](W) writer structure"]
impl crate::Writable for EvtcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets EVTCFG to value 0"]
impl crate::Resettable for EvtcfgSpec {
    const RESET_VALUE: u32 = 0;
}
