import { useState, useEffect } from "react";
import { invoke, Channel } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import Container from "react-bootstrap/Container";
import Alert from "react-bootstrap/Alert";
import Form from "react-bootstrap/Form";
import Row from "react-bootstrap/Row";
import Image from "react-bootstrap/Image";
import Col from "react-bootstrap/Col";
import Button from "react-bootstrap/Button";
import Modal from "react-bootstrap/Modal";
import ButtonGroup from "react-bootstrap/ButtonGroup";
import logo from "./logo.png";
import { TrayIcon } from "@tauri-apps/api/tray";
import SuccessAlert from "./success-alert";

interface MP3Info {
  path: string;
  location: string;
  filename: string;
  artist: string;
  album: string;
  album_artist: string | null;
  cover: Uint8Array;
  title: string;
  cover_base64: string | null;
  cover_description: string | null;
}

interface CommandError {
  kind: "NotFound" | "DatabaseError";
  message: string;
}
function base64ToBytes(base64Input: string): Uint8Array {
  const base64Data = base64Input.includes(",")
    ? base64Input.split(",")[1]
    : base64Input;
  const encoder = new TextEncoder();
  return encoder.encode(atob(base64Data));
}
function App() {
  const [showAlert, setShowAlert] = useState(false);
  const [file, setFile] = useState("");
  const [info, setInfo] = useState<MP3Info>(null);
  const [coverImage, setCoverImage] = useState("");
  const [events, setEvents] = useState("");
  const [enableEvents, setEnableEvents] = useState(true);
  const receivedEvents = {};
  async function openFile() {
    await invoke<string>("open_file");
  }
  async function openCoverFile() {
    await invoke<string>("open_cover_file", { tags: info });
  }
  async function saveFile() {
    if (!info?.title || !info.album || !info.artist) {
      throw new Error(`no mp3 info loaded`);
    }
    info.cover = base64ToBytes(coverImage);
    info.cover_base64 = coverImage;
    await invoke<string>("save_file", { info });
  }
  async function getInfo() {
    await invoke<MP3Info>("get_info");
  }
  TrayIcon.new({ tooltip: "awesome tray tooltip" }).then((tray) => {
    tray.setTooltip("MP3 ID3 Tag Editor").then(() => {
      console.log(`tray setup`);
    });
  });
  async function setupListeners() {
    await listen<MP3Info>("file-selected", (event) => {
      console.log(`file-selected`, { event });
      if (!info?.title || !info?.artist || !info?.album) {
        console.log({ event });
      }
      setInfo(event.payload);
      let cover_base64 = info?.cover_base64 ?? event?.payload?.cover_base64;
    });
    await listen<MP3Info>("file-saved", (event) => {
      console.log(`file-saved`, { event });
      setShowAlert(true);
    });
    await listen<MP3Info>("cover-selected", (event) => {
      console.log(`cover-selected`, { event });
      const payload = event?.payload;
      const cover_base64 = payload?.cover_base64 ?? info.cover_base64;
      console.log(cover_base64);
      if (cover_base64) {
        setInfo({
          ...info,
          ...(payload ?? {}),
          cover: base64ToBytes(cover_base64),
          cover_base64,
        });
        if (typeof event?.payload !== "string" && event?.payload) {
          setCoverImage(cover_base64);
        }
        console.log(cover_base64);
      } else {
        console.log(`undefined cover_base64`, { event });
      }
    });
  }
  const noInfoSet = info === null;
  const hasInfo = !noInfoSet;
  useEffect(() => {
    setupListeners().then(() => {
      console.log(`listeners setup`);
    });
    return () => {};
  }, []);
  console.log({ info });
  return (
    <Container>
      {showAlert ? <SuccessAlert /> : null}

      <Row>
        <Col md={4}>
          <center>
            <Row>
              <Col>
                <Image src={logo} width="300" height="300" />
              </Col>
            </Row>
            <Row>
              <Col>
                <Button
                  variant="warning"
                  onClick={(e) => {
                    e.preventDefault();
                    openFile();
                  }}
                  type="button"
                >
                  Open File
                </Button>
              </Col>
            </Row>
          </center>
        </Col>
        <Col md={8}>
          <Form>
            <Row>
              <Col>
                <Form.Group className="mb-3" controlId="title-name">
                  <Form.Label>Location</Form.Label>
                  <Form.Control
                    type="text"
                    size="sm"
                    readOnly
                    defaultValue={info?.path}
                  />
                </Form.Group>
                <Form.Group className="mb-3" controlId="title-name">
                  <Form.Label>Filename</Form.Label>
                  <Form.Control
                    type="text"
                    size="sm"
                    readOnly
                    defaultValue={info?.filename}
                  />
                </Form.Group>
              </Col>
            </Row>
            <Row>
              <Col md={8}>
                <Form.Group className="mb-3" controlId="title-name">
                  <Form.Label>Title</Form.Label>
                  <Form.Control
                    type="text"
                    size="sm"
                    disabled={noInfoSet}
                    placeholder="Unknown Title"
                    value={info?.title ?? ""}
                    onChange={(e) => {
                      setInfo({ ...info, title: e.target.value });
                    }}
                  />
                </Form.Group>

                <Form.Group className="mb-3" controlId="artist-name">
                  <Form.Label>Artist</Form.Label>
                  <Form.Control
                    type="text"
                    size="sm"
                    disabled={noInfoSet}
                    placeholder="Unknown Artist"
                    value={info?.artist ?? ""}
                    onChange={(e) => {
                      setInfo({ ...info, artist: e.target.value });
                    }}
                  />
                </Form.Group>

                <Form.Group className="mb-3" controlId="album-name">
                  <Form.Label>Album</Form.Label>
                  <Form.Control
                    type="text"
                    size="sm"
                    disabled={noInfoSet}
                    placeholder="Unknown Album"
                    onChange={(e) => {
                      setInfo({ ...info, album: e.target.value });
                    }}
                    value={info?.album ?? ""}
                  />
                </Form.Group>

                <Form.Group className="mb-3" controlId="album-artist-name">
                  <Form.Label>Album Artist</Form.Label>
                  <Form.Control
                    type="text"
                    size="sm"
                    placeholder="Unknown Album Artist"
                    disabled={noInfoSet}
                    value={info?.album_artist ?? ""}
                    onChange={(e) => {
                      setInfo({ ...info, album_artist: e.target.value });
                    }}
                  />
                </Form.Group>
                <Button
                  variant="primary"
                  type="button"
                  disabled={noInfoSet}

                  onClick={(e) => {
                    e.preventDefault();
                    saveFile();
                  }}
                >
                  Save
                </Button>
              </Col>
              <Col md={4}>
                {hasInfo ? (
                  <center>
                    <Image
                      src={info?.cover_base64}
                      thumbnail
                      onClick={(e) => {
                        e.preventDefault();
                        openCoverFile();
                      }}
                    />
                    <Button
                      disabled={noInfoSet}
                      variant={
                        info?.cover_base64?.length > 0 ? "danger" : "success"
                      }
                      onClick={(e) => {
                        e.preventDefault();
                        openCoverFile();
                      }}
                      type="button"
                    >
                      {info?.cover_base64 ? "Change" : "Set Cover"} Image
                    </Button>
                  </center>
                ) : null}
              </Col>
            </Row>
          </Form>
        </Col>
      </Row>
      <Row>
        <Col>
          <em>
            This is a minimalistic ID3 editor for MP3 files. This is free and
            open-source and will stay like that forever. If you find any bugs or
            want to contribute please head to its GitHub repository{" "}
            <a href="https://github.com/gabrielfalcao/mp3-tag-editor/">
              https://github.com/gabrielfalcao/mp3-tag-editor
            </a>
          </em>
        </Col>
      </Row>
    </Container>
  );
}

export default App;
