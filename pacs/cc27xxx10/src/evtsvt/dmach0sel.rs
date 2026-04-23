#[doc = "Register `DMACH0SEL` reader"]
pub type R = crate::R<Dmach0selSpec>;
#[doc = "Register `DMACH0SEL` writer"]
pub type W = crate::W<Dmach0selSpec>;
#[doc = "Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "13: Selects uart1rxtrg as channel source"]
    Uart1rxtrg = 13,
    #[doc = "0: Selects spi0txtrg as channel source"]
    Spi0txtrg = 0,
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
            13 => Some(Ipid::Uart1rxtrg),
            0 => Some(Ipid::Spi0txtrg),
            _ => None,
        }
    }
    #[doc = "Selects uart1rxtrg as channel source"]
    #[inline(always)]
    pub fn is_uart1rxtrg(&self) -> bool {
        *self == Ipid::Uart1rxtrg
    }
    #[doc = "Selects spi0txtrg as channel source"]
    #[inline(always)]
    pub fn is_spi0txtrg(&self) -> bool {
        *self == Ipid::Spi0txtrg
    }
}
#[doc = "Field `IPID` writer - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
pub type IpidW<'a, REG> = crate::FieldWriter<'a, REG, 4, Ipid>;
impl<'a, REG> IpidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects uart1rxtrg as channel source"]
    #[inline(always)]
    pub fn uart1rxtrg(self) -> &'a mut crate::W<REG> {
        self.variant(Ipid::Uart1rxtrg)
    }
    #[doc = "Selects spi0txtrg as channel source"]
    #[inline(always)]
    pub fn spi0txtrg(self) -> &'a mut crate::W<REG> {
        self.variant(Ipid::Spi0txtrg)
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
    pub fn ipid(&mut self) -> IpidW<Dmach0selSpec> {
        IpidW::new(self, 0)
    }
}
#[doc = "Output Selection for DMA CH0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dmach0sel::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dmach0sel::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach0selSpec;
impl crate::RegisterSpec for Dmach0selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach0sel::R`](R) reader structure"]
impl crate::Readable for Dmach0selSpec {}
#[doc = "`write(|w| ..)` method takes [`dmach0sel::W`](W) writer structure"]
impl crate::Writable for Dmach0selSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DMACH0SEL to value 0"]
impl crate::Resettable for Dmach0selSpec {
    const RESET_VALUE: u32 = 0;
}
