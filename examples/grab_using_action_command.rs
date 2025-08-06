use pylon_cxx::{ActionTriggerConfiguration, Cleanup, GigETransportLayer, RegistrationMode};

const COUNT_IMAGES_TO_GRAB: u32 = 100;

fn main() -> anyhow::Result<()> {
    // Before using any pylon methods, the pylon runtime must be initialized.
    let pylon = pylon_cxx::Pylon::new();

    // Create an instant camera object with the camera device found first.
    let camera = pylon_cxx::TlFactory::instance(pylon).create_first_device()?;
    let layer = GigETransportLayer::new()?;

    // Print the model name of the camera.
    println!("Using device {:?}", camera.device_info().model_name()?);

    let device_key = 0x1;
    let group_key = 0xdeadbeef;
    let action_config = ActionTriggerConfiguration::new(
        device_key,
        group_key,
        ActionTriggerConfiguration::ALL_GROUP_MASK,
    )?;

    camera.register_configuration(action_config, RegistrationMode::Append, Cleanup::Delete)?;

    camera.open()?;

    // camera.enum_node("PixelFormat")?.set_value("RGB8")?;

    // Start the grabbing of COUNT_IMAGES_TO_GRAB images.
    // The cameras won't transmit any image data, because they are configured to wait for an
    // action command.
    camera.start_grabbing(&pylon_cxx::GrabOptions::default().count(COUNT_IMAGES_TO_GRAB))?;

    // Now we issue the action command to all devices in the subnet.
    // The devices with a matching DeviceKey, GroupKey and valid GroupMask will grab an image.
    layer.issue_action_command(
        device_key,
        group_key,
        ActionTriggerConfiguration::ALL_GROUP_MASK,
        "255.255.255.255",
    )?;

    match camera.node_map()?.enum_node("PixelFormat") {
        Ok(node) => println!(
            "pixel format: {}",
            node.value().unwrap_or("could not read value".to_string())
        ),
        Err(e) => eprintln!("Ignoring error getting PixelFormat node: {}", e),
    };

    let mut grab_result = pylon_cxx::GrabResult::new()?;

    // Camera.StopGrabbing() is called automatically by the RetrieveResult() method
    // when c_countOfImagesToGrab images have been retrieved.
    while camera.is_grabbing() {
        // Wait for an image and then retrieve it. A timeout of 5000 ms is used.
        camera.retrieve_result(
            5000,
            &mut grab_result,
            pylon_cxx::TimeoutHandling::ThrowException,
        )?;

        // Image grabbed successfully?
        if grab_result.grab_succeeded()? {
            // Access the image data.
            println!("SizeX: {}", grab_result.width()?);
            println!("SizeY: {}", grab_result.height()?);

            let image_buffer = grab_result.buffer()?;
            println!("Value of first pixel: {}\n", image_buffer[0]);
        } else {
            println!(
                "Error: {} {}",
                grab_result.error_code()?,
                grab_result.error_description()?
            );
        }
    }

    Ok(())
}
