# Third-party notices

The code libraries inside Niyeay are in `THIRD_PARTY_LIBRARIES.md`.

## khnormal

`crates/dictionary/src/khmer.rs` is based on `khnormal` from the
[Khmer Character Specification](https://github.com/sillsdev/khmer-character-specification).

> MIT License
>
> Copyright (c) 2021-2024, SIL Global.
>
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.

## Khmer Text Transliteration

Most Latin spellings in `data/dictionary` come from [Khmer Text Transliteration](https://github.com/Chhunneng/khmer-text-transliteration). The spelling rules and the guessed spellings were learned from it.

> MIT License
>
> Copyright (c) 2025 Chrea Chanchhunneng
>
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.

## Samdei Type

Most Khmer words in `data/dictionary`, and how often words and word pairs occur, come from the word language model of [Samdei Type Mini](https://huggingface.co/samdei/samdei-type-mini). Changes: only words with a known or guessed spelling, stored in another format.

Copyright 2026 The Samdei Type Authors. Licensed under the Apache License 2.0, the same license as Niyeay.

The counts were made from HPLT v2 (CC0), FineWeb-2 (ODC-By 1.0), the Khmer side of the Asian Language Treebank (CC BY 4.0) and chat sentences by Samdei Type (CC BY 4.0). The Common Crawl Terms of Use apply to the text of HPLT v2 and FineWeb-2.

Chat spellings and place names come from [Samdei Type Resources](https://huggingface.co/datasets/samdei/samdei-type-resources), CC0 1.0.

## Samdei Type Mini

The files in `data/sentence-model` are the sentence model [Samdei Type Mini](https://huggingface.co/samdei/samdei-type-mini). Changes: other file names, and only the files that Niyeay needs.

Copyright 2026 The Samdei Type Authors. Licensed under the Apache License 2.0, the same license as Niyeay.

The model was trained on [pretraining](https://huggingface.co/datasets/samdei/samdei-type-pretraining-data) and [fine-tuning](https://huggingface.co/datasets/samdei/samdei-type-finetuning-data) data by Samdei Type (CC BY-SA 4.0), whose pages list every source. Part of the fine-tuning pairs were spelled with a table derived from the Khmer Text Transliteration dataset above.

## ICU Khmer dictionary

Some Khmer words in `data/dictionary` come from the Khmer dictionary of [ICU](https://github.com/unicode-org/icu).

Copyright (C) 2016 and later: Unicode, Inc. and others. Copyright (c) 2011-2015 International Business Machines Corporation and others.

> UNICODE LICENSE V3
>
> COPYRIGHT AND PERMISSION NOTICE
>
> Copyright © 1991-2026 Unicode, Inc.
>
> NOTICE TO USER: Carefully read the following legal agreement. BY
> DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
> SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
> TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
> DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.
>
> Permission is hereby granted, free of charge, to any person obtaining a
> copy of data files and any associated documentation (the "Data Files") or
> software and any associated documentation (the "Software") to deal in the
> Data Files or Software without restriction, including without limitation
> the rights to use, copy, modify, merge, publish, distribute, and/or sell
> copies of the Data Files or Software, and to permit persons to whom the
> Data Files or Software are furnished to do so, provided that either (a)
> this copyright and permission notice appear with all copies of the Data
> Files or Software, or (b) this copyright and permission notice appear in
> associated Documentation.
>
> THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
> KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
> MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
> THIRD PARTY RIGHTS.
>
> IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
> BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
> OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
> WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
> ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
> FILES OR SOFTWARE.
>
> Except as contained in this notice, the name of a copyright holder shall
> not be used in advertising or otherwise to promote the sale, use or other
> dealings in these Data Files or Software without prior written
> authorization of the copyright holder.

## Voice typing

These works are not part of Niyeay. They are downloaded from their makers when
the user installs voice typing, together with their own licenses.

[Krama Khmer ASR v3](https://huggingface.co/Nukthean/krama-asr-khmer-onnx) by Nukthean, Apache License 2.0.

[Python](https://www.python.org) by the Python Software Foundation, PSF License. For the Mac it is the version of [python-build-standalone](https://github.com/astral-sh/python-build-standalone) by Astral, together with the licenses of the libraries inside.

[NumPy](https://numpy.org) by the NumPy Developers, BSD 3-Clause License.

[ONNX Runtime](https://onnxruntime.ai) by Microsoft, MIT License.

## SCOWL / English Speller Database

`data/dictionary/english.txt` is made from the [English Speller Database](https://wordlist.aspell.net).

> Copyright 2000-2026 by Kevin Atkinson
>
> Permission to use, copy, modify, distribute, and sell any part of the English
> Speller Database (ESDB, previously known as SCOWLv2), or word lists
> created from it, is hereby granted without fee, provided that the above
> copyright notice appears in all copies and that both the above copyright
> notice and this notice appear in supporting documentation.  Kevin Atkinson
> makes no representations about the suitability of this database for any
> purpose.  It is provided "as is" without express or implied warranty.
>
> ESDB is derived from many sources, most of which are in the Public Domain.
> Data from the Corpus of Contemporary American English (COCA) was also used.
>
> All data from COCA comes from 3-gram data that is not freely available;
> however, the usage is within the rights given by the NDA that was signed when
> purchasing the data.  Data from COCA is also used in such a way that a
> separate COCA license is not required as long as this notice is preserved.
> More information on COCA is available at https://www.english-corpora.org/.
>
> The primary source of words for ESDB comes from 12dicts and ENABLE2K.  Both
> are in the Public Domain, but Alan Beale <biljir@pobox.com> deserves special
> credit as he is the author of 12dicts and a major contributor to ENABLE2K.  In
> addition, he gave me an incredible amount of feedback and created a number of
> special lists in order to help improve the overall quality of ESDB.

## WebView2 Loader

The pages of Niyeay are shown by [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/), a part of Windows. Niyeay contains a small file from Microsoft that finds it.

> Copyright (C) Microsoft Corporation. All rights reserved.
>
> Redistribution and use in source and binary forms, with or without
> modification, are permitted provided that the following conditions are
> met:
>
> * Redistributions of source code must retain the above copyright
> notice, this list of conditions and the following disclaimer.
>
> * Redistributions in binary form must reproduce the above
> copyright notice, this list of conditions and the following disclaimer
> in the documentation and/or other materials provided with the
> distribution.
>
> * The name of Microsoft Corporation, or the names of its contributors
> may not be used to endorse or promote products derived from this
> software without specific prior written permission.
>
> THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
> "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
> LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
> A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
> OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
> SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
> LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
> DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
> THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
> (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
> OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

## Rust standard library

Copyright The Rust Project Developers (see [the list](https://thanks.rust-lang.org)). Licensed under the Apache License 2.0, the same license as Niyeay. Its Unicode tables are under the Unicode License v3, like the ICU Khmer dictionary.
