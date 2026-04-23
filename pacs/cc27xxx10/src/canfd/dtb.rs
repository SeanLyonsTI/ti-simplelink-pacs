#[doc = "Register `DTB` reader"]
pub type R = crate::R<DtbSpec>;
#[doc = "Register `DTB` writer"]
pub type W = crate::W<DtbSpec>;
#[doc = "This bit field is used to select DTB mux digital output signals.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "7: Selects test group 7"]
    Grp7 = 7,
    #[doc = "6: Selects test group 6"]
    Grp6 = 6,
    #[doc = "5: Selects test group 5"]
    Grp5 = 5,
    #[doc = "4: Selects test group 4"]
    Grp4 = 4,
    #[doc = "3: Selects test group 3"]
    Grp3 = 3,
    #[doc = "2: Selects test group 2"]
    Grp2 = 2,
    #[doc = "1: Selects test group 1"]
    Grp1 = 1,
    #[doc = "0: DTB output from peripheral is 0x0."]
    Disable = 0,
}
impl From<Sel> for u8 {
    #[inline(always)]
    fn from(variant: Sel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sel {
    type Ux = u8;
}
impl crate::IsEnum for Sel {}
#[doc = "Field `SEL` reader - This bit field is used to select DTB mux digital output signals."]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel {
        match self.bits {
            7 => Sel::Grp7,
            6 => Sel::Grp6,
            5 => Sel::Grp5,
            4 => Sel::Grp4,
            3 => Sel::Grp3,
            2 => Sel::Grp2,
            1 => Sel::Grp1,
            0 => Sel::Disable,
            _ => unreachable!(),
        }
    }
    #[doc = "Selects test group 7"]
    #[inline(always)]
    pub fn is_grp7(&self) -> bool {
        *self == Sel::Grp7
    }
    #[doc = "Selects test group 6"]
    #[inline(always)]
    pub fn is_grp6(&self) -> bool {
        *self == Sel::Grp6
    }
    #[doc = "Selects test group 5"]
    #[inline(always)]
    pub fn is_grp5(&self) -> bool {
        *self == Sel::Grp5
    }
    #[doc = "Selects test group 4"]
    #[inline(always)]
    pub fn is_grp4(&self) -> bool {
        *self == Sel::Grp4
    }
    #[doc = "Selects test group 3"]
    #[inline(always)]
    pub fn is_grp3(&self) -> bool {
        *self == Sel::Grp3
    }
    #[doc = "Selects test group 2"]
    #[inline(always)]
    pub fn is_grp2(&self) -> bool {
        *self == Sel::Grp2
    }
    #[doc = "Selects test group 1"]
    #[inline(always)]
    pub fn is_grp1(&self) -> bool {
        *self == Sel::Grp1
    }
    #[doc = "DTB output from peripheral is 0x0."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Sel::Disable
    }
}
#[doc = "Field `SEL` writer - This bit field is used to select DTB mux digital output signals."]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 3, Sel, crate::Safe>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects test group 7"]
    #[inline(always)]
    pub fn grp7(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Grp7)
    }
    #[doc = "Selects test group 6"]
    #[inline(always)]
    pub fn grp6(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Grp6)
    }
    #[doc = "Selects test group 5"]
    #[inline(always)]
    pub fn grp5(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Grp5)
    }
    #[doc = "Selects test group 4"]
    #[inline(always)]
    pub fn grp4(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Grp4)
    }
    #[doc = "Selects test group 3"]
    #[inline(always)]
    pub fn grp3(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Grp3)
    }
    #[doc = "Selects test group 2"]
    #[inline(always)]
    pub fn grp2(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Grp2)
    }
    #[doc = "Selects test group 1"]
    #[inline(always)]
    pub fn grp1(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Grp1)
    }
    #[doc = "DTB output from peripheral is 0x0."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Disable)
    }
}
impl R {
    #[doc = "Bits 0:2 - This bit field is used to select DTB mux digital output signals."]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - This bit field is used to select DTB mux digital output signals."]
    #[inline(always)]
    #[must_use]
    pub fn sel(&mut self) -> SelW<DtbSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "Digital Test Bus. This register is used to bring out some internal signals of the peripheral on digital test bus (DTB).\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtb::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtb::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DtbSpec;
impl crate::RegisterSpec for DtbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtb::R`](R) reader structure"]
impl crate::Readable for DtbSpec {}
#[doc = "`write(|w| ..)` method takes [`dtb::W`](W) writer structure"]
impl crate::Writable for DtbSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTB to value 0"]
impl crate::Resettable for DtbSpec {
    const RESET_VALUE: u32 = 0;
}
