# Niyeay Development Roadmap

## Phase 0 - Foundation
- [x] Initialize Tauri 2
- [x] Initialize React and TypeScript
- [x] Configure Rust workspace
- [x] Create Claude Code skills
- [x] Configure Git
- [x] Document architecture

## Phase 1 - Transliteration Engine and Basic Typing
- [ ] Research Romanized Khmer conventions
- [ ] Define transliteration rules
- [x] Build dictionary module
- [x] Add a large word list that may be published
- [x] Implement candidate generation
- [x] Implement candidate ranking
- [x] Support automatic conversion
- [x] Convert whole sentences
- [x] Keep English words as typed
- [x] Support candidate selection
- [x] Khmer numbers and punctuation
- [x] Remember which candidate the user picks
- [x] Optional sentence model that helps to choose words
- [ ] Write Rust tests
- [x] Build input interface
- [x] Build candidate panel
- [x] Add keyboard navigation
- [x] Add Khmer Unicode support

## Phase 2 - Windows Integration
- [x] Floating window
- [x] Implement global shortcuts
- [x] Implement clipboard insertion
- [x] Focus management
- [x] Main window with settings
- [x] Own words of the user
- [x] Import and export own words
- [x] Shortcut that can be changed
- [x] Start with Windows
- [x] Convert selected text in any program
- [x] Choose English or Khmer for the app
- [x] Guide for new users
- [x] Report a wrong word
- [x] Corrected words reach everybody without a new version
- [ ] Improved text insertion

## Phase 3 - Voice Recognition
- [x] Evaluate Khmer ASR model
- [x] Implement audio recording
- [x] Implement Python service
- [x] Add CPU inference
- [ ] Add optional GPU acceleration
- [x] Add transcription interface
- [x] Choose and try a microphone
- [x] Shortcut for speaking: press or hold
- [x] Question marks after spoken questions
- [x] Digits for spoken numbers
- [x] Latin letters for some spoken English words
- [x] Names from the user's own words in voice typing
- [x] Install the voice service and model for users
- [x] Build a setup file
- [ ] Test the installation on a new Windows

## Phase 4 - Release
- [ ] Performance benchmarks
- [ ] Hardware compatibility tests
- [ ] Security review
- [ ] Installation documentation
- [x] Add the licenses of all included libraries to the notices
- [ ] Contribution guidelines
- [x] Public release
- [x] Test version for Macs with an Apple chip
- [ ] Mac version that updates by itself and is signed by Apple

## After the first release
- [ ] Research native Windows TSF
- [ ] Prototype native IME
