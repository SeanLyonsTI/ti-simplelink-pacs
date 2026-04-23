#[doc = "Register `DTBCTL2` reader"]
pub type R = crate::R<Dtbctl2Spec>;
#[doc = "Register `DTBCTL2` writer"]
pub type W = crate::W<Dtbctl2Spec>;
#[doc = "Enable divider on second clock path\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clk2diven {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Clk2diven> for bool {
    #[inline(always)]
    fn from(variant: Clk2diven) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLK2DIVEN` reader - Enable divider on second clock path"]
pub type Clk2divenR = crate::BitReader<Clk2diven>;
impl Clk2divenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clk2diven {
        match self.bits {
            true => Clk2diven::En,
            false => Clk2diven::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Clk2diven::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Clk2diven::Dis
    }
}
#[doc = "Field `CLK2DIVEN` writer - Enable divider on second clock path"]
pub type Clk2divenW<'a, REG> = crate::BitWriter<'a, REG, Clk2diven>;
impl<'a, REG> Clk2divenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Clk2diven::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Clk2diven::Dis)
    }
}
#[doc = "These bits are used to configure the divider value.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Clk2divval {
    #[doc = "3: Divide by 16"]
    Divby16 = 3,
    #[doc = "2: Divide by 8"]
    Divby8 = 2,
    #[doc = "1: Divide by 4"]
    Divby4 = 1,
    #[doc = "0: Divide by 2"]
    Divby2 = 0,
}
impl From<Clk2divval> for u8 {
    #[inline(always)]
    fn from(variant: Clk2divval) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Clk2divval {
    type Ux = u8;
}
impl crate::IsEnum for Clk2divval {}
#[doc = "Field `CLK2DIVVAL` reader - These bits are used to configure the divider value."]
pub type Clk2divvalR = crate::FieldReader<Clk2divval>;
impl Clk2divvalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clk2divval {
        match self.bits {
            3 => Clk2divval::Divby16,
            2 => Clk2divval::Divby8,
            1 => Clk2divval::Divby4,
            0 => Clk2divval::Divby2,
            _ => unreachable!(),
        }
    }
    #[doc = "Divide by 16"]
    #[inline(always)]
    pub fn is_divby16(&self) -> bool {
        *self == Clk2divval::Divby16
    }
    #[doc = "Divide by 8"]
    #[inline(always)]
    pub fn is_divby8(&self) -> bool {
        *self == Clk2divval::Divby8
    }
    #[doc = "Divide by 4"]
    #[inline(always)]
    pub fn is_divby4(&self) -> bool {
        *self == Clk2divval::Divby4
    }
    #[doc = "Divide by 2"]
    #[inline(always)]
    pub fn is_divby2(&self) -> bool {
        *self == Clk2divval::Divby2
    }
}
#[doc = "Field `CLK2DIVVAL` writer - These bits are used to configure the divider value."]
pub type Clk2divvalW<'a, REG> = crate::FieldWriter<'a, REG, 2, Clk2divval, crate::Safe>;
impl<'a, REG> Clk2divvalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Divide by 16"]
    #[inline(always)]
    pub fn divby16(self) -> &'a mut crate::W<REG> {
        self.variant(Clk2divval::Divby16)
    }
    #[doc = "Divide by 8"]
    #[inline(always)]
    pub fn divby8(self) -> &'a mut crate::W<REG> {
        self.variant(Clk2divval::Divby8)
    }
    #[doc = "Divide by 4"]
    #[inline(always)]
    pub fn divby4(self) -> &'a mut crate::W<REG> {
        self.variant(Clk2divval::Divby4)
    }
    #[doc = "Divide by 2"]
    #[inline(always)]
    pub fn divby2(self) -> &'a mut crate::W<REG> {
        self.variant(Clk2divval::Divby2)
    }
}
#[doc = "Select the clock that needs to be routed to a DTB other than DTB0\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Clksel2 {
    #[doc = "1: Select CLKSVT (48 MHz)"]
    Clksvt = 1,
    #[doc = "0: Select CLKULL (24 MHz during ACTIVE, 32kHz during STANDBY)"]
    Clkull = 0,
}
impl From<Clksel2> for u8 {
    #[inline(always)]
    fn from(variant: Clksel2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Clksel2 {
    type Ux = u8;
}
impl crate::IsEnum for Clksel2 {}
#[doc = "Field `CLKSEL2` reader - Select the clock that needs to be routed to a DTB other than DTB0"]
pub type Clksel2R = crate::FieldReader<Clksel2>;
impl Clksel2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Clksel2> {
        match self.bits {
            1 => Some(Clksel2::Clksvt),
            0 => Some(Clksel2::Clkull),
            _ => None,
        }
    }
    #[doc = "Select CLKSVT (48 MHz)"]
    #[inline(always)]
    pub fn is_clksvt(&self) -> bool {
        *self == Clksel2::Clksvt
    }
    #[doc = "Select CLKULL (24 MHz during ACTIVE, 32kHz during STANDBY)"]
    #[inline(always)]
    pub fn is_clkull(&self) -> bool {
        *self == Clksel2::Clkull
    }
}
#[doc = "Field `CLKSEL2` writer - Select the clock that needs to be routed to a DTB other than DTB0"]
pub type Clksel2W<'a, REG> = crate::FieldWriter<'a, REG, 3, Clksel2>;
impl<'a, REG> Clksel2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Select CLKSVT (48 MHz)"]
    #[inline(always)]
    pub fn clksvt(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel2::Clksvt)
    }
    #[doc = "Select CLKULL (24 MHz during ACTIVE, 32kHz during STANDBY)"]
    #[inline(always)]
    pub fn clkull(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel2::Clkull)
    }
}
#[doc = "Field `CLK2DTBSEL` reader - Select a DTB other than DTB0 to route the clock. Value of 0 indicates that clock 2 won't be sent to DTB."]
pub type Clk2dtbselR = crate::FieldReader;
#[doc = "Field `CLK2DTBSEL` writer - Select a DTB other than DTB0 to route the clock. Value of 0 indicates that clock 2 won't be sent to DTB."]
pub type Clk2dtbselW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bit 0 - Enable divider on second clock path"]
    #[inline(always)]
    pub fn clk2diven(&self) -> Clk2divenR {
        Clk2divenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - These bits are used to configure the divider value."]
    #[inline(always)]
    pub fn clk2divval(&self) -> Clk2divvalR {
        Clk2divvalR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 5:7 - Select the clock that needs to be routed to a DTB other than DTB0"]
    #[inline(always)]
    pub fn clksel2(&self) -> Clksel2R {
        Clksel2R::new(((self.bits >> 5) & 7) as u8)
    }
    #[doc = "Bits 10:13 - Select a DTB other than DTB0 to route the clock. Value of 0 indicates that clock 2 won't be sent to DTB."]
    #[inline(always)]
    pub fn clk2dtbsel(&self) -> Clk2dtbselR {
        Clk2dtbselR::new(((self.bits >> 10) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Enable divider on second clock path"]
    #[inline(always)]
    #[must_use]
    pub fn clk2diven(&mut self) -> Clk2divenW<Dtbctl2Spec> {
        Clk2divenW::new(self, 0)
    }
    #[doc = "Bits 1:2 - These bits are used to configure the divider value."]
    #[inline(always)]
    #[must_use]
    pub fn clk2divval(&mut self) -> Clk2divvalW<Dtbctl2Spec> {
        Clk2divvalW::new(self, 1)
    }
    #[doc = "Bits 5:7 - Select the clock that needs to be routed to a DTB other than DTB0"]
    #[inline(always)]
    #[must_use]
    pub fn clksel2(&mut self) -> Clksel2W<Dtbctl2Spec> {
        Clksel2W::new(self, 5)
    }
    #[doc = "Bits 10:13 - Select a DTB other than DTB0 to route the clock. Value of 0 indicates that clock 2 won't be sent to DTB."]
    #[inline(always)]
    #[must_use]
    pub fn clk2dtbsel(&mut self) -> Clk2dtbselW<Dtbctl2Spec> {
        Clk2dtbselW::new(self, 10)
    }
}
#[doc = "Digital test bus mux control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtbctl2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtbctl2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtbctl2Spec;
impl crate::RegisterSpec for Dtbctl2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtbctl2::R`](R) reader structure"]
impl crate::Readable for Dtbctl2Spec {}
#[doc = "`write(|w| ..)` method takes [`dtbctl2::W`](W) writer structure"]
impl crate::Writable for Dtbctl2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTBCTL2 to value 0"]
impl crate::Resettable for Dtbctl2Spec {
    const RESET_VALUE: u32 = 0;
}
