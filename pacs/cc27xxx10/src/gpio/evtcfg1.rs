#[doc = "Register `EVTCFG1` reader"]
pub type R = crate::R<Evtcfg1Spec>;
#[doc = "Register `EVTCFG1` writer"]
pub type W = crate::W<Evtcfg1Spec>;
#[doc = "This is used to select DIO for event generation. For example, DIOSEL = 0x0 selects DIO0 and DIOSEL = 0x8 selects DIO8.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Diosel {
    #[doc = "63: Maximum value"]
    Maximum = 63,
    #[doc = "0: Minimum value"]
    Minimum = 0,
}
impl From<Diosel> for u8 {
    #[inline(always)]
    fn from(variant: Diosel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Diosel {
    type Ux = u8;
}
impl crate::IsEnum for Diosel {}
#[doc = "Field `DIOSEL` reader - This is used to select DIO for event generation. For example, DIOSEL = 0x0 selects DIO0 and DIOSEL = 0x8 selects DIO8."]
pub type DioselR = crate::FieldReader<Diosel>;
impl DioselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Diosel> {
        match self.bits {
            63 => Some(Diosel::Maximum),
            0 => Some(Diosel::Minimum),
            _ => None,
        }
    }
    #[doc = "Maximum value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Diosel::Maximum
    }
    #[doc = "Minimum value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Diosel::Minimum
    }
}
#[doc = "Field `DIOSEL` writer - This is used to select DIO for event generation. For example, DIOSEL = 0x0 selects DIO0 and DIOSEL = 0x8 selects DIO8."]
pub type DioselW<'a, REG> = crate::FieldWriter<'a, REG, 6, Diosel>;
impl<'a, REG> DioselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Maximum value"]
    #[inline(always)]
    pub fn maximum(self) -> &'a mut crate::W<REG> {
        self.variant(Diosel::Maximum)
    }
    #[doc = "Minimum value"]
    #[inline(always)]
    pub fn minimum(self) -> &'a mut crate::W<REG> {
        self.variant(Diosel::Minimum)
    }
}
#[doc = "Enables GPIO to publish edge qualified selected DIO event on SVT event fabric. Design note: The edge detector flop is cleared automatically for the selected DIO once the event is published.\n\nValue on reset: 0"]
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
#[doc = "Field `EVTEN` reader - Enables GPIO to publish edge qualified selected DIO event on SVT event fabric. Design note: The edge detector flop is cleared automatically for the selected DIO once the event is published."]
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
#[doc = "Field `EVTEN` writer - Enables GPIO to publish edge qualified selected DIO event on SVT event fabric. Design note: The edge detector flop is cleared automatically for the selected DIO once the event is published."]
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
impl R {
    #[doc = "Bits 0:5 - This is used to select DIO for event generation. For example, DIOSEL = 0x0 selects DIO0 and DIOSEL = 0x8 selects DIO8."]
    #[inline(always)]
    pub fn diosel(&self) -> DioselR {
        DioselR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 8 - Enables GPIO to publish edge qualified selected DIO event on SVT event fabric. Design note: The edge detector flop is cleared automatically for the selected DIO once the event is published."]
    #[inline(always)]
    pub fn evten(&self) -> EvtenR {
        EvtenR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:5 - This is used to select DIO for event generation. For example, DIOSEL = 0x0 selects DIO0 and DIOSEL = 0x8 selects DIO8."]
    #[inline(always)]
    #[must_use]
    pub fn diosel(&mut self) -> DioselW<Evtcfg1Spec> {
        DioselW::new(self, 0)
    }
    #[doc = "Bit 8 - Enables GPIO to publish edge qualified selected DIO event on SVT event fabric. Design note: The edge detector flop is cleared automatically for the selected DIO once the event is published."]
    #[inline(always)]
    #[must_use]
    pub fn evten(&mut self) -> EvtenW<Evtcfg1Spec> {
        EvtenW::new(self, 8)
    }
}
#[doc = "Event configuration 1. This register is used to select DIO for GPIO to publish event on SVT event fabric. It also contains enable bit that is used to mask the event.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtcfg1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtcfg1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtcfg1Spec;
impl crate::RegisterSpec for Evtcfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evtcfg1::R`](R) reader structure"]
impl crate::Readable for Evtcfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`evtcfg1::W`](W) writer structure"]
impl crate::Writable for Evtcfg1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets EVTCFG1 to value 0"]
impl crate::Resettable for Evtcfg1Spec {
    const RESET_VALUE: u32 = 0;
}
