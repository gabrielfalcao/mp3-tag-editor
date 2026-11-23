import { useState, useEffect } from "react";
import { invoke, Channel } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import Container from "react-bootstrap/Container";
import Alert from "react-bootstrap/Alert";

import Row from "react-bootstrap/Row";
import Col from "react-bootstrap/Col";
import Button from "react-bootstrap/Button";
import Modal from "react-bootstrap/Modal";

interface MP3Info {
  path: string;
}

interface Info {
  name: string;
  age: number;
}
interface CommandError {
  kind: "NotFound" | "DatabaseError";
  message: string;
}

function App() {
  const [file, setFile] = useState("");
  const [info, setInfo] = useState("");
  const [events, setEvents] = useState("");
  const [enableEvents, setEnableEvents] = useState(true);
  const receivedEvents = {};

  async function openFile() {
    await invoke<string>("open_file");
  }
  async function getInfo(): Info {
    await invoke<string>("get_info");
  }
  async function setupListeners() {
    await listen<string>("file-selected", (event) => {
      /* setEvents({ ...(receivedEvents || {}), ...{ [event.event]: event.id } }); */
      console.log({ event });
      setFile(event.payload);
    });
    await listen<Info>("info-sent", (event) => {
      /* setEvents({ ...(receivedEvents || {}), ...{ [event.event]: event.id } }); */
      console.log({ event });
      setInfo(event.payload);
    });
  }
  useEffect(() => {
    if (enableEvents) {
      setupListeners().then(() => {
        setEnableEvents(false);
      });
    }
  }, setEnableEvents);
  return (
    <Container>
      <Row>
        <Col>
          <Modal.Dialog>
            <Modal.Header
              closeButton
              onHide={() => {
                setFile("");
              }}
            >
              <Modal.Title>Open File</Modal.Title>
            </Modal.Header>

            <Modal.Body>
              <Button
                variant="danger"
                onClick={(e) => {
                  e.preventDefault();
                  openFile();
                }}
                type="button"
              >
                Open File
              </Button>
            </Modal.Body>

            {file?.length > 0 && (
              <Modal.Footer>
                <Alert key="light" variant="light">
                  {file}
                </Alert>
              </Modal.Footer>
            )}
          </Modal.Dialog>
        </Col>
      </Row>
      <Row>
        <Col>
          <Button
            variant="info"
            onClick={async (e) => {
              e.preventDefault();
              let info = await getInfo();
              console.log({ info });
              setInfo(info);
            }}
            type="button"
          >
            Get Info
          </Button>
        </Col>
      </Row>
      <Row>
        <Col>
          <Button
            variant="warning"
            onClick={async (e) => {
              e.preventDefault();
              console.log({ receivedEvents });
            }}
            type="button"
          >
            Log Received Events
          </Button>
        </Col>
      </Row>
    </Container>
  );
}

export default App;
