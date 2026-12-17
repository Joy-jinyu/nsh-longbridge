// A file upload written in TSX: what `onFiles` gave shown as `got:…`, and a
// list whose remove buttons take the names out.
import { mount, signal, Text, View } from "nsh";
import { FileUpload, FileUploadDescription, FileUploadDropzone, FileUploadItem, FileUploadList, FileUploadTitle } from "nsh-longbridge";

const names = signal<string[]>(["a.pdf"]);
const got = signal("");

function App() {
  return (
    <View style={{ width: 400 }}>
      <FileUpload
        multiple
        accept={[{ name: "Documents", extensions: ["pdf"] }]}
        onFiles={(e) => {
          got.set(`files:${e.files.map((f) => `${f.name}=${f.data.length}`).join(",")} uris:${e.uris.join(",")}`);
          names.set([...names(), ...e.uris.map((u) => u.split("/").pop() ?? u)]);
        }}
      >
        <FileUploadDropzone testID="zone">
          <FileUploadTitle>Drop files</FileUploadTitle>
          <FileUploadDescription>PDF only</FileUploadDescription>
        </FileUploadDropzone>
        <FileUploadList>
          {names().map((name) => (
            <FileUploadItem removable removeAccessibilityLabel={`Remove ${name}`} onRemove={() => names.set(names().filter((n) => n !== name))}>
              {name}
            </FileUploadItem>
          ))}
        </FileUploadList>
      </FileUpload>
      <Text>{`got:${got()}`}</Text>
    </View>
  );
}

mount(App);
