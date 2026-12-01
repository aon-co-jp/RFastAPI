# -*- coding: utf-8 -*-
"""CPython拡張 rfastapi_cext のビルド(Python 3、setuptools)。
  python setup_cext.py build_ext --build-lib <出力dir> --build-temp <作業dir>"""
from setuptools import Extension, setup

setup(
    name="rfastapi-cext",
    version="0.0.0",
    ext_modules=[Extension("rfastapi_cext", ["c/rfastapi_pyext.c"], include_dirs=["c"])],
    script_args=None,
)
