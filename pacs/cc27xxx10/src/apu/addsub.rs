#[doc = "Register `ADDSUB` reader"]
pub type R = crate::R<AddsubSpec>;
#[doc = "Register `ADDSUB` writer"]
pub type W = crate::W<AddsubSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Op {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Acc = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Addk = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Sub = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Add = 0,
}
impl From<Op> for u8 {
    #[inline(always)]
    fn from(variant: Op) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Op {
    type Ux = u8;
}
impl crate::IsEnum for Op {}
#[doc = "Field `OP` reader - Internal. Only to be used through TI provided API."]
pub type OpR = crate::FieldReader<Op>;
impl OpR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Op {
        match self.bits {
            3 => Op::Acc,
            2 => Op::Addk,
            1 => Op::Sub,
            0 => Op::Add,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_acc(&self) -> bool {
        *self == Op::Acc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_addk(&self) -> bool {
        *self == Op::Addk
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sub(&self) -> bool {
        *self == Op::Sub
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_add(&self) -> bool {
        *self == Op::Add
    }
}
#[doc = "Field `OP` writer - Internal. Only to be used through TI provided API."]
pub type OpW<'a, REG> = crate::FieldWriter<'a, REG, 2, Op, crate::Safe>;
impl<'a, REG> OpW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc(self) -> &'a mut crate::W<REG> {
        self.variant(Op::Acc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn addk(self) -> &'a mut crate::W<REG> {
        self.variant(Op::Addk)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sub(self) -> &'a mut crate::W<REG> {
        self.variant(Op::Sub)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn add(self) -> &'a mut crate::W<REG> {
        self.variant(Op::Add)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Rndadd {
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Awayz = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Nearu = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ninf = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pinf = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Zero = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Neare = 0,
}
impl From<Rndadd> for u8 {
    #[inline(always)]
    fn from(variant: Rndadd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rndadd {
    type Ux = u8;
}
impl crate::IsEnum for Rndadd {}
#[doc = "Field `RNDADD` reader - Internal. Only to be used through TI provided API."]
pub type RndaddR = crate::FieldReader<Rndadd>;
impl RndaddR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rndadd> {
        match self.bits {
            5 => Some(Rndadd::Awayz),
            4 => Some(Rndadd::Nearu),
            3 => Some(Rndadd::Ninf),
            2 => Some(Rndadd::Pinf),
            1 => Some(Rndadd::Zero),
            0 => Some(Rndadd::Neare),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_awayz(&self) -> bool {
        *self == Rndadd::Awayz
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_nearu(&self) -> bool {
        *self == Rndadd::Nearu
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ninf(&self) -> bool {
        *self == Rndadd::Ninf
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pinf(&self) -> bool {
        *self == Rndadd::Pinf
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Rndadd::Zero
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_neare(&self) -> bool {
        *self == Rndadd::Neare
    }
}
#[doc = "Field `RNDADD` writer - Internal. Only to be used through TI provided API."]
pub type RndaddW<'a, REG> = crate::FieldWriter<'a, REG, 3, Rndadd>;
impl<'a, REG> RndaddW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn awayz(self) -> &'a mut crate::W<REG> {
        self.variant(Rndadd::Awayz)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nearu(self) -> &'a mut crate::W<REG> {
        self.variant(Rndadd::Nearu)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ninf(self) -> &'a mut crate::W<REG> {
        self.variant(Rndadd::Ninf)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pinf(self) -> &'a mut crate::W<REG> {
        self.variant(Rndadd::Pinf)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Rndadd::Zero)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn neare(self) -> &'a mut crate::W<REG> {
        self.variant(Rndadd::Neare)
    }
}
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn op(&self) -> OpR {
        OpR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rndadd(&self) -> RndaddR {
        RndaddR::new(((self.bits >> 2) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn op(&mut self) -> OpW<AddsubSpec> {
        OpW::new(self, 0)
    }
    #[doc = "Bits 2:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rndadd(&mut self) -> RndaddW<AddsubSpec> {
        RndaddW::new(self, 2)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`addsub::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`addsub::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AddsubSpec;
impl crate::RegisterSpec for AddsubSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`addsub::R`](R) reader structure"]
impl crate::Readable for AddsubSpec {}
#[doc = "`write(|w| ..)` method takes [`addsub::W`](W) writer structure"]
impl crate::Writable for AddsubSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ADDSUB to value 0"]
impl crate::Resettable for AddsubSpec {
    const RESET_VALUE: u32 = 0;
}
