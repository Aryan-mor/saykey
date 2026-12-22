import { SettingsSection } from "@/shared/ui/settings-section";
import { PhraseList } from "./phrase-list";

/** The phrases that delete the last sentence or cancel the recording. */
export const VoiceCommandsSection = () => (
  <SettingsSection
    title="Voice commands"
    description="Phrases that act on the recording instead of being written. Choose ones you never dictate; without a phrase, a command is off. Separate several with commas."
  >
    <PhraseList
      command="deleteSentence"
      label="Delete the last sentence"
      description="Removes what you said since the previous period, question mark or exclamation mark in this recording."
      placeholder="Type a phrase, e.g. scratch that"
    />
    <PhraseList
      command="cancel"
      label="Cancel the recording"
      description="Say it last, then pause or release the hotkey. Nothing is inserted or saved to history."
      placeholder="Type a phrase, e.g. cancel recording"
    />
  </SettingsSection>
);
