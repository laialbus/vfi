"""Every name the engine's module offers is on the list below.

The shell reaches the engine through `vfi_boundary` and nothing else, so what
that module offers is the whole of what the shell can ask. A name added to it
is a line added here, where a reader of the diff sees it.
"""

import unittest

import vfi_boundary

# The operations, and under each class the calls it answers.
_OFFERED = (
    "Job",
    "Job.is_finished",
    "Job.steps",
    "Job.stop",
    "Job.take",
    "catalogue",
    "company",
    "premises_held",
    "ranked_list",
    "stand_in",
    "stand_in_corpus",
    "today",
)


def _python_s_own(name):
    """Whether a name is one Python gives every module and class."""
    return name.startswith("__") and name.endswith("__")


def _offered():
    """Returns every name the module offers, and those of each class in it."""
    names = []
    for name in dir(vfi_boundary):
        if _python_s_own(name):
            continue
        names.append(name)
        offered = getattr(vfi_boundary, name)
        if isinstance(offered, type):
            names.extend(
                f"{name}.{inner}" for inner in dir(offered)
                if not _python_s_own(inner))
    return sorted(names)


class SurfaceTest(unittest.TestCase):

    def test_the_module_offers_no_name_the_list_does_not_hold(self):
        unlisted = [name for name in _offered() if name not in _OFFERED]

        self.assertEqual(unlisted, [])

    def test_the_module_offers_every_name_the_list_holds(self):
        offered = _offered()
        missing = [name for name in sorted(_OFFERED) if name not in offered]

        self.assertEqual(missing, [])

    def test_the_module_states_the_names_it_offers(self):
        self.assertEqual(
            sorted(vfi_boundary.__all__),
            sorted(name for name in _OFFERED if "." not in name))
