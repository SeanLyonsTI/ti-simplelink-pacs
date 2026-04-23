#[doc = "Register `DIRCFG` reader"]
pub type R = crate::R<DircfgSpec>;
#[doc = "Register `DIRCFG` writer"]
pub type W = crate::W<DircfgSpec>;
#[doc = "The field configures the AD0 data pin direction\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ad0 {
    #[doc = "2: Output"]
    Out = 2,
    #[doc = "1: Input"]
    In = 1,
    #[doc = "0: Not in use (disabled)"]
    Dis = 0,
}
impl From<Ad0> for u8 {
    #[inline(always)]
    fn from(variant: Ad0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ad0 {
    type Ux = u8;
}
impl crate::IsEnum for Ad0 {}
#[doc = "Field `AD0` reader - The field configures the AD0 data pin direction"]
pub type Ad0R = crate::FieldReader<Ad0>;
impl Ad0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ad0> {
        match self.bits {
            2 => Some(Ad0::Out),
            1 => Some(Ad0::In),
            0 => Some(Ad0::Dis),
            _ => None,
        }
    }
    #[doc = "Output"]
    #[inline(always)]
    pub fn is_out(&self) -> bool {
        *self == Ad0::Out
    }
    #[doc = "Input"]
    #[inline(always)]
    pub fn is_in(&self) -> bool {
        *self == Ad0::In
    }
    #[doc = "Not in use (disabled)"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ad0::Dis
    }
}
#[doc = "Field `AD0` writer - The field configures the AD0 data pin direction"]
pub type Ad0W<'a, REG> = crate::FieldWriter<'a, REG, 2, Ad0>;
impl<'a, REG> Ad0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Output"]
    #[inline(always)]
    pub fn out(self) -> &'a mut crate::W<REG> {
        self.variant(Ad0::Out)
    }
    #[doc = "Input"]
    #[inline(always)]
    pub fn in_(self) -> &'a mut crate::W<REG> {
        self.variant(Ad0::In)
    }
    #[doc = "Not in use (disabled)"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ad0::Dis)
    }
}
#[doc = "The field configures the AD1 data pin direction\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ad1 {
    #[doc = "2: Output"]
    Out = 2,
    #[doc = "1: Input"]
    In = 1,
    #[doc = "0: Not in use (disabled)"]
    Dis = 0,
}
impl From<Ad1> for u8 {
    #[inline(always)]
    fn from(variant: Ad1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ad1 {
    type Ux = u8;
}
impl crate::IsEnum for Ad1 {}
#[doc = "Field `AD1` reader - The field configures the AD1 data pin direction"]
pub type Ad1R = crate::FieldReader<Ad1>;
impl Ad1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ad1> {
        match self.bits {
            2 => Some(Ad1::Out),
            1 => Some(Ad1::In),
            0 => Some(Ad1::Dis),
            _ => None,
        }
    }
    #[doc = "Output"]
    #[inline(always)]
    pub fn is_out(&self) -> bool {
        *self == Ad1::Out
    }
    #[doc = "Input"]
    #[inline(always)]
    pub fn is_in(&self) -> bool {
        *self == Ad1::In
    }
    #[doc = "Not in use (disabled)"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ad1::Dis
    }
}
#[doc = "Field `AD1` writer - The field configures the AD1 data pin direction"]
pub type Ad1W<'a, REG> = crate::FieldWriter<'a, REG, 2, Ad1>;
impl<'a, REG> Ad1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Output"]
    #[inline(always)]
    pub fn out(self) -> &'a mut crate::W<REG> {
        self.variant(Ad1::Out)
    }
    #[doc = "Input"]
    #[inline(always)]
    pub fn in_(self) -> &'a mut crate::W<REG> {
        self.variant(Ad1::In)
    }
    #[doc = "Not in use (disabled)"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ad1::Dis)
    }
}
impl R {
    #[doc = "Bits 0:1 - The field configures the AD0 data pin direction"]
    #[inline(always)]
    pub fn ad0(&self) -> Ad0R {
        Ad0R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:5 - The field configures the AD1 data pin direction"]
    #[inline(always)]
    pub fn ad1(&self) -> Ad1R {
        Ad1R::new(((self.bits >> 4) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - The field configures the AD0 data pin direction"]
    #[inline(always)]
    #[must_use]
    pub fn ad0(&mut self) -> Ad0W<DircfgSpec> {
        Ad0W::new(self, 0)
    }
    #[doc = "Bits 4:5 - The field configures the AD1 data pin direction"]
    #[inline(always)]
    #[must_use]
    pub fn ad1(&mut self) -> Ad1W<DircfgSpec> {
        Ad1W::new(self, 4)
    }
}
#[doc = "This register configures the direction of data pins(AD0/AD1)\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dircfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dircfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DircfgSpec;
impl crate::RegisterSpec for DircfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dircfg::R`](R) reader structure"]
impl crate::Readable for DircfgSpec {}
#[doc = "`write(|w| ..)` method takes [`dircfg::W`](W) writer structure"]
impl crate::Writable for DircfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DIRCFG to value 0"]
impl crate::Resettable for DircfgSpec {
    const RESET_VALUE: u32 = 0;
}
