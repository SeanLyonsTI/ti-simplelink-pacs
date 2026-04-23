#[doc = "Register `DMACH3SEL` reader"]
pub type R = crate::R<Dmach3selSpec>;
#[doc = "Register `DMACH3SEL` writer"]
pub type W = crate::W<Dmach3selSpec>;
#[doc = "Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "7: Selects uart0rxtrg as channel source"]
    Uart0rxtrg = 7,
    #[doc = "5: Selects adc0trg as channel source"]
    Adc0trg = 5,
}
impl From<Ipid> for u8 {
    #[inline(always)]
    fn from(variant: Ipid) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ipid {
    type Ux = u8;
}
impl crate::IsEnum for Ipid {}
#[doc = "Field `IPID` reader - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
pub type IpidR = crate::FieldReader<Ipid>;
impl IpidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ipid> {
        match self.bits {
            7 => Some(Ipid::Uart0rxtrg),
            5 => Some(Ipid::Adc0trg),
            _ => None,
        }
    }
    #[doc = "Selects uart0rxtrg as channel source"]
    #[inline(always)]
    pub fn is_uart0rxtrg(&self) -> bool {
        *self == Ipid::Uart0rxtrg
    }
    #[doc = "Selects adc0trg as channel source"]
    #[inline(always)]
    pub fn is_adc0trg(&self) -> bool {
        *self == Ipid::Adc0trg
    }
}
#[doc = "Field `IPID` writer - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
pub type IpidW<'a, REG> = crate::FieldWriter<'a, REG, 4, Ipid>;
impl<'a, REG> IpidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects uart0rxtrg as channel source"]
    #[inline(always)]
    pub fn uart0rxtrg(self) -> &'a mut crate::W<REG> {
        self.variant(Ipid::Uart0rxtrg)
    }
    #[doc = "Selects adc0trg as channel source"]
    #[inline(always)]
    pub fn adc0trg(self) -> &'a mut crate::W<REG> {
        self.variant(Ipid::Adc0trg)
    }
}
impl R {
    #[doc = "Bits 0:3 - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
    #[inline(always)]
    #[must_use]
    pub fn ipid(&mut self) -> IpidW<Dmach3selSpec> {
        IpidW::new(self, 0)
    }
}
#[doc = "Output Selection for DMA CH3\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dmach3sel::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dmach3sel::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach3selSpec;
impl crate::RegisterSpec for Dmach3selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach3sel::R`](R) reader structure"]
impl crate::Readable for Dmach3selSpec {}
#[doc = "`write(|w| ..)` method takes [`dmach3sel::W`](W) writer structure"]
impl crate::Writable for Dmach3selSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DMACH3SEL to value 0"]
impl crate::Resettable for Dmach3selSpec {
    const RESET_VALUE: u32 = 0;
}
