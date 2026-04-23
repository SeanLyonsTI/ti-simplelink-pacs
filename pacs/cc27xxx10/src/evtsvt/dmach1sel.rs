#[doc = "Register `DMACH1SEL` reader"]
pub type R = crate::R<Dmach1selSpec>;
#[doc = "Register `DMACH1SEL` writer"]
pub type W = crate::W<Dmach1selSpec>;
#[doc = "Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "12: Selects uart1txtrg as channel source"]
    Uart1txtrg = 12,
    #[doc = "1: Selects spi0rxtrg as channel source"]
    Spi0rxtrg = 1,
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
            12 => Some(Ipid::Uart1txtrg),
            1 => Some(Ipid::Spi0rxtrg),
            _ => None,
        }
    }
    #[doc = "Selects uart1txtrg as channel source"]
    #[inline(always)]
    pub fn is_uart1txtrg(&self) -> bool {
        *self == Ipid::Uart1txtrg
    }
    #[doc = "Selects spi0rxtrg as channel source"]
    #[inline(always)]
    pub fn is_spi0rxtrg(&self) -> bool {
        *self == Ipid::Spi0rxtrg
    }
}
#[doc = "Field `IPID` writer - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
pub type IpidW<'a, REG> = crate::FieldWriter<'a, REG, 4, Ipid>;
impl<'a, REG> IpidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects uart1txtrg as channel source"]
    #[inline(always)]
    pub fn uart1txtrg(self) -> &'a mut crate::W<REG> {
        self.variant(Ipid::Uart1txtrg)
    }
    #[doc = "Selects spi0rxtrg as channel source"]
    #[inline(always)]
    pub fn spi0rxtrg(self) -> &'a mut crate::W<REG> {
        self.variant(Ipid::Spi0rxtrg)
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
    pub fn ipid(&mut self) -> IpidW<Dmach1selSpec> {
        IpidW::new(self, 0)
    }
}
#[doc = "Output Selection for DMA CH1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dmach1sel::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dmach1sel::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach1selSpec;
impl crate::RegisterSpec for Dmach1selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach1sel::R`](R) reader structure"]
impl crate::Readable for Dmach1selSpec {}
#[doc = "`write(|w| ..)` method takes [`dmach1sel::W`](W) writer structure"]
impl crate::Writable for Dmach1selSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DMACH1SEL to value 0"]
impl crate::Resettable for Dmach1selSpec {
    const RESET_VALUE: u32 = 0;
}
