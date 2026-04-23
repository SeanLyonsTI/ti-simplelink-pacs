#[doc = "Register `IFADCLF` reader"]
pub type R = crate::R<IfadclfSpec>;
#[doc = "Register `IFADCLF` writer"]
pub type W = crate::W<IfadclfSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Int3 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Int3> for u8 {
    #[inline(always)]
    fn from(variant: Int3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Int3 {
    type Ux = u8;
}
impl crate::IsEnum for Int3 {}
#[doc = "Field `INT3` reader - Internal. Only to be used through TI provided API."]
pub type Int3R = crate::FieldReader<Int3>;
impl Int3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Int3> {
        match self.bits {
            15 => Some(Int3::Ones),
            0 => Some(Int3::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Int3::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Int3::Zeros
    }
}
#[doc = "Field `INT3` writer - Internal. Only to be used through TI provided API."]
pub type Int3W<'a, REG> = crate::FieldWriter<'a, REG, 4, Int3>;
impl<'a, REG> Int3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Int3::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Int3::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ff1 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Ff1> for u8 {
    #[inline(always)]
    fn from(variant: Ff1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ff1 {
    type Ux = u8;
}
impl crate::IsEnum for Ff1 {}
#[doc = "Field `FF1` reader - Internal. Only to be used through TI provided API."]
pub type Ff1R = crate::FieldReader<Ff1>;
impl Ff1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ff1> {
        match self.bits {
            15 => Some(Ff1::Ones),
            0 => Some(Ff1::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Ff1::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Ff1::Zeros
    }
}
#[doc = "Field `FF1` writer - Internal. Only to be used through TI provided API."]
pub type Ff1W<'a, REG> = crate::FieldWriter<'a, REG, 4, Ff1>;
impl<'a, REG> Ff1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Ff1::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Ff1::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ff2 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Ff2> for u8 {
    #[inline(always)]
    fn from(variant: Ff2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ff2 {
    type Ux = u8;
}
impl crate::IsEnum for Ff2 {}
#[doc = "Field `FF2` reader - Internal. Only to be used through TI provided API."]
pub type Ff2R = crate::FieldReader<Ff2>;
impl Ff2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ff2> {
        match self.bits {
            15 => Some(Ff2::Ones),
            0 => Some(Ff2::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Ff2::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Ff2::Zeros
    }
}
#[doc = "Field `FF2` writer - Internal. Only to be used through TI provided API."]
pub type Ff2W<'a, REG> = crate::FieldWriter<'a, REG, 4, Ff2>;
impl<'a, REG> Ff2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Ff2::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Ff2::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ff3 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Ff3> for u8 {
    #[inline(always)]
    fn from(variant: Ff3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ff3 {
    type Ux = u8;
}
impl crate::IsEnum for Ff3 {}
#[doc = "Field `FF3` reader - Internal. Only to be used through TI provided API."]
pub type Ff3R = crate::FieldReader<Ff3>;
impl Ff3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ff3> {
        match self.bits {
            15 => Some(Ff3::Ones),
            0 => Some(Ff3::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Ff3::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Ff3::Zeros
    }
}
#[doc = "Field `FF3` writer - Internal. Only to be used through TI provided API."]
pub type Ff3W<'a, REG> = crate::FieldWriter<'a, REG, 4, Ff3>;
impl<'a, REG> Ff3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Ff3::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Ff3::Zeros)
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn int3(&self) -> Int3R {
        Int3R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ff1(&self) -> Ff1R {
        Ff1R::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ff2(&self) -> Ff2R {
        Ff2R::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ff3(&self) -> Ff3R {
        Ff3R::new(((self.bits >> 12) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn int3(&mut self) -> Int3W<IfadclfSpec> {
        Int3W::new(self, 0)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ff1(&mut self) -> Ff1W<IfadclfSpec> {
        Ff1W::new(self, 4)
    }
    #[doc = "Bits 8:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ff2(&mut self) -> Ff2W<IfadclfSpec> {
        Ff2W::new(self, 8)
    }
    #[doc = "Bits 12:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ff3(&mut self) -> Ff3W<IfadclfSpec> {
        Ff3W::new(self, 12)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadclf::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadclf::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IfadclfSpec;
impl crate::RegisterSpec for IfadclfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ifadclf::R`](R) reader structure"]
impl crate::Readable for IfadclfSpec {}
#[doc = "`write(|w| ..)` method takes [`ifadclf::W`](W) writer structure"]
impl crate::Writable for IfadclfSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IFADCLF to value 0"]
impl crate::Resettable for IfadclfSpec {
    const RESET_VALUE: u32 = 0;
}
